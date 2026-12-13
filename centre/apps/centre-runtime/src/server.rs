use std::net::SocketAddr;

use anyhow::{Context, Result};
use centre_core::RuntimeConfig;
use sqlx::postgres::PgPoolOptions;
use tokio::signal;
use tracing_subscriber::EnvFilter;

use crate::routes::build_router;
use crate::shutdown::{spawn_replacement_process, ShutdownController, ShutdownKind};
use crate::state::AppState;

pub async fn run_foreground(process_mode: &str) -> Result<()> {
    init_tracing()?;
    let config = RuntimeConfig::from_env()?;
    run_with_config(config, process_mode).await
}

pub async fn run_with_config(config: RuntimeConfig, process_mode: &str) -> Result<()> {
    tracing::info!(
        bind = %config.listen_addr(),
        process_mode,
        "CBT Centre Runtime starting (Phase 13)"
    );

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await
        .context("failed to connect to centre PostgreSQL")?;

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .context("failed to run centre migrations")?;

    // Mark schema phase for operators inspecting schema_meta.
    let _ = sqlx::query(
        "INSERT INTO schema_meta (key, value) VALUES ('phase', '17-monitoring') \
         ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()",
    )
    .execute(&pool)
    .await;

    let shutdown = ShutdownController::new();
    let state = AppState::new(pool, &config, process_mode, shutdown.clone());
    let instance_id = state.instance_id;
    crate::discovery::spawn(state.clone());
    let app = build_router(state).into_make_service_with_connect_info::<SocketAddr>();

    let addr: SocketAddr = config
        .listen_addr()
        .parse()
        .context("invalid HOST:PORT")?;
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .with_context(|| format!("failed to bind {addr}"))?;

    tracing::info!(%addr, %instance_id, "centre-runtime listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal(shutdown.clone()))
        .await
        .context("server error")?;

    if shutdown.kind() == ShutdownKind::Restart {
        // Listener is closed — safe to bind the same port in the child.
        match spawn_replacement_process() {
            Ok(()) => tracing::info!("Runtime restart handed off to replacement process"),
            Err(err) => tracing::error!(error = %err, "failed to spawn replacement Runtime"),
        }
    }

    tracing::info!("centre-runtime shut down gracefully");
    Ok(())
}

fn init_tracing() -> Result<()> {
    let filter = EnvFilter::from_default_env().add_directive("info".parse()?);
    // Avoid double-init when Windows service re-enters.
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .json()
        .try_init();
    Ok(())
}

async fn shutdown_signal(shutdown: ShutdownController) {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
        shutdown.request_exit();
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
        shutdown.request_exit();
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    let admin = async {
        let mut rx = shutdown.subscribe();
        loop {
            if matches!(
                *rx.borrow(),
                ShutdownKind::Restart | ShutdownKind::Exit
            ) {
                break;
            }
            if rx.changed().await.is_err() {
                break;
            }
        }
    };

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
        _ = admin => {},
    }

    tracing::info!(kind = ?shutdown.kind(), "shutdown signal received");
}

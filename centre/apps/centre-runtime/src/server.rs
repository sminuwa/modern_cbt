use std::net::SocketAddr;

use std::path::PathBuf;
use std::str::FromStr;
use std::time::Duration;

use anyhow::{Context, Result};
use centre_core::RuntimeConfig;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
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
        database = %config.database_url,
        "CBT Centre Runtime starting"
    );

    let centre_dir = PathBuf::from(&config.centre_data_dir);
    let package_key = crate::package_key::load_or_create(&centre_dir)
        .context("failed to load exam package key")?;
    centre_sync::set_package_key(package_key);
    let packages_dir = PathBuf::from(&config.sync_data_dir).join("packages");
    match centre_sync::migrate_plaintext_packages(&packages_dir) {
        Ok(0) => {}
        Ok(n) => tracing::info!(migrated = n, "sealed existing plaintext exam packages"),
        Err(err) => tracing::error!(error = %err, "could not seal existing exam packages"),
    }

    if let Some(parent) = sqlite_file_parent(&config.database_url) {
        std::fs::create_dir_all(&parent).with_context(|| format!("create {}", parent.display()))?;
    }
    let options = SqliteConnectOptions::from_str(&config.database_url)
        .context("DATABASE_URL must be a sqlite URL")?
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(8));
    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .connect_with(options)
        .await
        .context("failed to open centre SQLite database")?;

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .context("failed to run centre migrations")?;

    let _ = sqlx::query(
        "INSERT INTO schema_meta (key, value) VALUES ('phase', 'sqlite-seal') \
         ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = datetime('now')",
    )
    .execute(&pool)
    .await;

    let shutdown = ShutdownController::new();
    let state = AppState::new(pool, &config, process_mode, shutdown.clone());
    let instance_id = state.instance_id;
    crate::discovery::spawn(state.clone());
    let app = build_router(state).into_make_service_with_connect_info::<SocketAddr>();

    let addr: SocketAddr = config.listen_addr().parse().context("invalid HOST:PORT")?;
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

fn sqlite_file_parent(url: &str) -> Option<PathBuf> {
    let path = sqlite_file_path(url)?;
    let parent = path.parent()?;
    if parent.as_os_str().is_empty() {
        None
    } else {
        Some(parent.to_path_buf())
    }
}

/// `sqlite:///C:/...` keeps the drive. `sqlite:///Users/...` is an absolute Unix path.
fn sqlite_file_path(url: &str) -> Option<PathBuf> {
    let rest = url.strip_prefix("sqlite:")?;
    if let Some(after) = rest.strip_prefix("///") {
        if after.len() >= 3 && after.as_bytes()[1] == b':' {
            return Some(PathBuf::from(after));
        }
        return Some(PathBuf::from(format!("/{after}")));
    }
    if let Some(relative) = rest.strip_prefix("//") {
        if relative.is_empty() {
            return None;
        }
        return Some(PathBuf::from(relative));
    }
    let trimmed = rest.trim_start_matches('/');
    if trimmed.is_empty() {
        None
    } else {
        Some(PathBuf::from(trimmed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn sqlite_migrations_apply_on_empty_file() {
        let root = std::env::temp_dir().join(format!("cbt-centre-{}-test", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("centre.db");
        let url = centre_core::sqlite_file_url(&path);
        let options = SqliteConnectOptions::from_str(&url)
            .unwrap()
            .create_if_missing(true)
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .unwrap();
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("centre sqlite migrations");
        let tables: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'candidate_sessions'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(tables, 1);

        crate::ops::put_centre_setting_bool(&pool, "exam_fullscreen_enabled", false)
            .await
            .unwrap();
        assert!(
            !crate::ops::get_centre_setting_bool(&pool, "exam_fullscreen_enabled", true)
                .await
                .unwrap()
        );

        let session_id = uuid::Uuid::new_v4();
        sqlx::query(
            "INSERT INTO sync_packages (package_id, version, content_sha256, path) VALUES (?1, '1', 'abc', '/tmp/x.json')",
        )
        .bind("pkg-1")
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query("INSERT INTO local_examinations (package_id, title, schedule) VALUES (?1, 'Biology', ?2)")
            .bind("pkg-1")
            .bind(serde_json::json!({"attempt_limit": 2}))
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO candidate_sessions (id, package_id, candidate_number, locked) VALUES (?1, 'pkg-1', 'C1', 0)",
        )
        .bind(session_id)
        .execute(&pool)
        .await
        .unwrap();
        let loaded: (uuid::Uuid, bool) =
            sqlx::query_as("SELECT id, locked FROM candidate_sessions WHERE package_id = 'pkg-1'")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(loaded.0, session_id);
        assert!(!loaded.1);
        assert_eq!(
            crate::ops::package_attempt_limit(&pool, "pkg-1")
                .await
                .unwrap(),
            2
        );
        sqlx::query(
            "INSERT INTO local_exam_candidates
                (package_id, candidate_number, candidate_name, registration_status, meta)
             VALUES ('pkg-1', 'C1', 'Ada Lovelace', 'registered', ?1)",
        )
        .bind(sqlx::types::Json(serde_json::json!({
            "first_name": "Ada",
            "programme": "CSC · Computer Science",
            "level": {"code": "200", "name": "Two Hundred"}
        })))
        .execute(&pool)
        .await
        .unwrap();
        let roster = crate::ops::list_exam_candidates(&pool, "pkg-1")
            .await
            .unwrap();
        assert_eq!(roster.len(), 1);
        assert_eq!(roster[0].programme.as_deref(), Some("CSC"));
        assert_eq!(roster[0].level.as_deref(), Some("200"));
        assert!(!roster[0].checked_in);

        use centre_sync::{enqueue_outbound, SyncStore};
        let mut store = crate::sync_store::CentreSyncStore::new(pool.clone(), root.join("sync"));
        let mut due = enqueue_outbound(
            uuid::Uuid::new_v4(),
            "result",
            serde_json::json!({"ok": true}),
        );
        let day = chrono::Utc::now().format("%Y-%m-%d");
        due.next_retry_at = Some(format!("{day}T00:00:00+00:00"));
        store.upsert_outbound(&due).await.unwrap();
        let mut later = enqueue_outbound(
            uuid::Uuid::new_v4(),
            "result",
            serde_json::json!({"ok": false}),
        );
        later.next_retry_at = Some("2099-01-01T00:00:00+00:00".into());
        store.upsert_outbound(&later).await.unwrap();
        let ready = store.list_outbound_due().await.unwrap();
        assert!(ready.iter().any(|row| row.event_id == due.event_id));
        assert!(ready.iter().all(|row| row.event_id != later.event_id));

        drop(store);
        drop(pool);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn sqlite_url_parent_keeps_windows_drive_and_unix_root() {
        assert_eq!(
            sqlite_file_parent("sqlite:///C:/ProgramData/CBT/centre/centre.db").unwrap(),
            PathBuf::from("C:/ProgramData/CBT/centre")
        );
        assert_eq!(
            sqlite_file_parent("sqlite:///Users/me/centre.db").unwrap(),
            PathBuf::from("/Users/me")
        );
        assert_eq!(
            sqlite_file_parent("sqlite://data/centre.db").unwrap(),
            PathBuf::from("data")
        );
        assert!(sqlite_file_parent("sqlite:centre.db").is_none());
    }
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
            if matches!(*rx.borrow(), ShutdownKind::Restart | ShutdownKind::Exit) {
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

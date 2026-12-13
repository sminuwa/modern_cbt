//! CBT Centre Runtime — Phase 10–12 native background service / local API.
//!
//! Commands:
//!   centre-runtime run         Foreground (dev / non-Windows)
//!   centre-runtime service     Windows SCM entrypoint
//!   centre-runtime install     Register Windows service (auto-start)
//!   centre-runtime uninstall   Remove Windows service
//!   centre-runtime status      Query Windows service state
//!
//! Closing Centre Manager must never stop this process.

mod discovery;
mod backup;
mod ops;
mod routes;
mod server;
mod service;
mod shutdown;
mod state;
mod sync_store;

use anyhow::Result;

fn main() -> Result<()> {
    // Prefer crate-local .env even when launched from the workspace root.
    let _ = dotenvy::from_filename("centre/apps/centre-runtime/.env")
        .or_else(|_| dotenvy::dotenv());

    let mut args = std::env::args().skip(1);
    let cmd = args.next().unwrap_or_else(|| "run".into());

    match cmd.as_str() {
        "run" | "foreground" => {
            let rt = tokio::runtime::Runtime::new()?;
            rt.block_on(server::run_foreground("foreground"))
        }
        "service" => service::run_as_service(),
        "install" => service::install_service(),
        "uninstall" => service::uninstall_service(),
        "status" => service::service_status(),
        "help" | "-h" | "--help" => {
            print_help();
            Ok(())
        }
        other => {
            eprintln!("Unknown command: {other}");
            print_help();
            std::process::exit(2);
        }
    }
}

fn print_help() {
    eprintln!(
        "CBT Centre Runtime\n\n\
         Usage:\n\
           centre-runtime run         Start API in foreground (default)\n\
           centre-runtime service     Windows service entry\n\
           centre-runtime install     Install as Windows service\n\
           centre-runtime uninstall   Uninstall Windows service\n\
           centre-runtime status      Service status (Windows)\n"
    );
}

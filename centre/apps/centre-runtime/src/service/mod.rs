//! Windows Service Control Manager integration (Phase 10).
//!
//! On non-Windows hosts, install/uninstall are documented stubs so the same
//! CLI works in local development (macOS/Linux).

#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use windows::{
    install_service, run_as_service, start_service, uninstall_service, service_status,
};

#[cfg(not(windows))]
mod unix;

#[cfg(not(windows))]
pub use unix::{
    install_service, run_as_service, start_service, uninstall_service, service_status,
};

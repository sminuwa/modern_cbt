//! Load Runtime configuration from install-friendly locations.
//!
//! Windows service CWD is often System32 — never rely on that alone.

use std::path::PathBuf;

/// Load `.env` / `runtime.env` from the most specific install path first.
pub fn load_runtime_env() {
    if let Ok(path) = std::env::var("CENTRE_RUNTIME_ENV") {
        let path = path.trim();
        if !path.is_empty() && dotenvy::from_filename(path).is_ok() {
            return;
        }
    }

    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("runtime.env"));
            candidates.push(dir.join(".env"));
        }
    }

    if let Ok(program_data) = std::env::var("PROGRAMDATA") {
        let base = PathBuf::from(program_data).join("CBT").join("centre");
        candidates.push(base.join("runtime.env"));
        candidates.push(base.join(".env"));
    }

    // Dev / monorepo fallbacks
    candidates.push(PathBuf::from("centre/apps/centre-runtime/.env"));
    candidates.push(PathBuf::from(".env"));

    for path in candidates {
        if path.is_file() && dotenvy::from_filename(&path).is_ok() {
            return;
        }
    }

    let _ = dotenvy::dotenv();
}

//! Venue stack: ProgramData dirs, runtime.env, and the Runtime service.
//!
//! The centre database is one SQLite file created by Runtime. Exam packages are sealed files.
//! Manager ensures Runtime is healthy on launch so ICT only links Cloud and downloads exams.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use serde_json::{json, Value};

#[cfg(windows)]
const SERVICE_NAME: &str = "CBTCentreRuntime";
const ADMIN_TOKEN_DEFAULT: &str = "dev-admin-token-change-me";

#[derive(Debug, Clone)]
pub struct CentrePaths {
    pub program_data: PathBuf,
    pub data_dir: PathBuf,
    pub database_file: PathBuf,
    pub runtime_env: PathBuf,
    pub log_dir: PathBuf,
}

impl CentrePaths {
    pub fn resolve() -> Self {
        let root = if let Some(pd) = std::env::var_os("PROGRAMDATA") {
            PathBuf::from(pd).join("CBT").join("centre")
        } else if let Some(home) = std::env::var_os("HOME") {
            PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("CBT")
                .join("centre")
        } else {
            PathBuf::from(r"C:\ProgramData").join("CBT").join("centre")
        };
        Self {
            program_data: root.clone(),
            data_dir: root.join("data"),
            database_file: root.join("centre.db"),
            runtime_env: root.join("runtime.env"),
            log_dir: root.join("logs"),
        }
    }
}

/// Resolve centre-runtime binary: env, sibling of Manager, Tauri sidecar naming, PATH.
pub fn resolve_runtime_binary() -> Result<PathBuf, String> {
    if let Ok(explicit) = std::env::var("CENTRE_RUNTIME_BIN") {
        let path = PathBuf::from(explicit.trim());
        if path.is_file() {
            return Ok(path);
        }
        return Err(format!(
            "CENTRE_RUNTIME_BIN is set but not a file: {}",
            path.display()
        ));
    }

    let name = if cfg!(windows) {
        "centre-runtime.exe"
    } else {
        "centre-runtime"
    };

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            // Sidecar next to Manager / in resources
            for cand in [
                dir.join(name),
                dir.join("resources").join(name),
                dir.join("sidecars").join(name),
            ] {
                if cand.is_file() {
                    return Ok(cand);
                }
            }
            // Tauri externalBin target-triple name during unpack edge cases
            if let Ok(rd) = fs::read_dir(dir) {
                for entry in rd.flatten() {
                    let p = entry.path();
                    let fname = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
                    if fname.starts_with("centre-runtime") && p.is_file() {
                        return Ok(p);
                    }
                }
            }
        }
    }

    // Dev workspace target/
    let mut roots = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        roots.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        for a in exe.ancestors().take(10) {
            roots.push(a.to_path_buf());
        }
    }
    for root in roots {
        for profile in ["debug", "release"] {
            let candidate = root.join("target").join(profile).join(name);
            if candidate.is_file() {
                return Ok(candidate);
            }
            for ancestor in root.ancestors().take(8) {
                let candidate = ancestor.join("target").join(profile).join(name);
                if candidate.is_file() {
                    return Ok(candidate);
                }
            }
        }
    }

    Err(format!(
        "Could not find {name}. Reinstall Centre Manager or set CENTRE_RUNTIME_BIN."
    ))
}

fn ensure_dirs(paths: &CentrePaths) -> Result<(), String> {
    for d in [
        &paths.program_data,
        &paths.data_dir,
        &paths.log_dir,
        &paths.data_dir.join("sync"),
        &paths.data_dir.join("backups"),
        &paths.data_dir.join("attendance"),
    ] {
        fs::create_dir_all(d).map_err(|e| format!("create {}: {e}", d.display()))?;
    }
    Ok(())
}

fn sqlite_url(path: &Path) -> String {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    };
    let text = absolute.to_string_lossy().replace('\\', "/");
    if text.starts_with('/') {
        format!("sqlite://{text}")
    } else {
        format!("sqlite:///{text}")
    }
}

fn write_runtime_env(paths: &CentrePaths) -> Result<(), String> {
    let database_url = sqlite_url(&paths.database_file);
    let admin = std::env::var("CENTRE_ADMIN_TOKEN")
        .or_else(|_| std::env::var("ADMIN_TOKEN"))
        .unwrap_or_else(|_| ADMIN_TOKEN_DEFAULT.into());

    let body = format!(
        r#"# Generated by Centre Manager all-in-one stack — do not hand-edit unless you know the layout.
HOST=0.0.0.0
PORT=9080
DATABASE_URL={database_url}
ADMIN_TOKEN={admin}
REQUIRE_LOOPBACK_DB=true
BIND_ADMIN_LOOPBACK_ONLY=true
CENTRE_NAME=CBT Examination Centre
DISCOVERY_ENABLED=true
DISCOVERY_UDP_PORT=49080
CENTRE_DATA_DIR={data_dir}
SYNC_DATA_DIR={sync_dir}
RUST_LOG=info,centre_runtime=info
"#,
        data_dir = paths.data_dir.display(),
        sync_dir = paths.data_dir.join("sync").display(),
    );

    // Also place next to runtime binary when possible (service + sibling lookup).
    fs::write(&paths.runtime_env, &body)
        .map_err(|e| format!("write {}: {e}", paths.runtime_env.display()))?;

    if let Ok(bin) = resolve_runtime_binary() {
        if let Some(dir) = bin.parent() {
            let _ = fs::write(dir.join("runtime.env"), &body);
            let _ = fs::write(dir.join(".env"), &body);
        }
    }

    // So child processes inherit even before dotenv.
    std::env::set_var("CENTRE_RUNTIME_ENV", paths.runtime_env.as_os_str());
    std::env::set_var("DATABASE_URL", &database_url);
    std::env::set_var("CENTRE_DATA_DIR", paths.data_dir.as_os_str());
    std::env::set_var("ADMIN_TOKEN", &admin);
    std::env::set_var("CENTRE_ADMIN_TOKEN", &admin);

    Ok(())
}

#[cfg(windows)]
fn service_running() -> bool {
    let out = Command::new("sc").args(["query", SERVICE_NAME]).output();
    match out {
        Ok(o) => String::from_utf8_lossy(&o.stdout).contains("RUNNING"),
        Err(_) => false,
    }
}

#[cfg(not(windows))]
fn service_running() -> bool {
    false
}

#[cfg(windows)]
fn try_start_service() -> Result<(), String> {
    if service_running() {
        return Ok(());
    }
    // Prefer Runtime CLI (loads env), then sc.exe
    if let Ok(bin) = resolve_runtime_binary() {
        let _ = Command::new(&bin).arg("start").status();
        if service_running() {
            return Ok(());
        }
    }
    let status = Command::new("sc")
        .args(["start", SERVICE_NAME])
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() || service_running() {
        return Ok(());
    }
    Err(format!("could not start Windows service {SERVICE_NAME}"))
}

fn spawn_detached_runtime(bin: &Path, paths: &CentrePaths) -> Result<u32, String> {
    let mut cmd = Command::new(bin);
    cmd.arg("run")
        .current_dir(paths.program_data.as_path())
        .env("CENTRE_RUNTIME_ENV", &paths.runtime_env)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x00000200;
        const DETACHED_PROCESS: u32 = 0x00000008;
        cmd.creation_flags(CREATE_NEW_PROCESS_GROUP | DETACHED_PROCESS);
    }

    let child = cmd
        .spawn()
        .map_err(|e| format!("spawn {}: {e}", bin.display()))?;
    Ok(child.id())
}

async fn wait_health(timeout_ms: u64) -> bool {
    let steps = (timeout_ms / 250).max(1);
    for _ in 0..steps {
        if crate::runtime_client::health().await.is_ok() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    false
}

/// Ensure ProgramData, runtime.env, and Runtime are up. Runtime opens the SQLite file itself.
pub async fn ensure_stack() -> Result<Value, String> {
    let paths = CentrePaths::resolve();
    ensure_dirs(&paths)?;
    write_runtime_env(&paths)?;

    let database = json!({
        "engine": "sqlite",
        "file": paths.database_file.display().to_string(),
    });

    if crate::runtime_client::health().await.is_ok() {
        return Ok(json!({
            "ok": true,
            "already_running": true,
            "paths": {
                "program_data": paths.program_data.display().to_string(),
                "data_dir": paths.data_dir.display().to_string(),
                "runtime_env": paths.runtime_env.display().to_string(),
            },
            "database": database,
            "runtime": { "mode": "existing", "healthy": true },
            "message": "Exam service is already running.",
        }));
    }

    let bin = resolve_runtime_binary()?;

    #[cfg(windows)]
    let (mode, pid, service_error) = match try_start_service() {
        Ok(()) => ("windows_service", None, None),
        Err(e) => {
            let pid = spawn_detached_runtime(&bin, &paths)?;
            ("detached", Some(pid), Some(e))
        }
    };

    #[cfg(not(windows))]
    let (mode, pid, service_error): (&str, Option<u32>, Option<String>) = {
        let pid = spawn_detached_runtime(&bin, &paths)?;
        ("detached", Some(pid), None)
    };

    let healthy = wait_health(15_000).await;
    Ok(json!({
        "ok": healthy,
        "already_running": false,
        "paths": {
            "program_data": paths.program_data.display().to_string(),
            "data_dir": paths.data_dir.display().to_string(),
            "runtime_env": paths.runtime_env.display().to_string(),
        },
        "database": database,
        "runtime": {
            "mode": mode,
            "path": bin.display().to_string(),
            "pid": pid,
            "healthy": healthy,
            "service_error": service_error,
        },
        "message": if healthy {
            "Exam service is ready."
        } else {
            "Started exam service but health check timed out — check logs under ProgramData\\CBT\\centre\\logs."
        },
    }))
}

pub fn stack_status() -> Value {
    let paths = CentrePaths::resolve();
    json!({
        "paths": {
            "program_data": paths.program_data.display().to_string(),
            "data_dir": paths.data_dir.display().to_string(),
            "runtime_env": paths.runtime_env.display().to_string(),
            "database_file": paths.database_file.display().to_string(),
        },
        "runtime_binary": resolve_runtime_binary().ok().map(|p| p.display().to_string()),
        "service_running": service_running(),
    })
}

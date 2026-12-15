//! All-in-one venue stack: ProgramData dirs, runtime.env, portable Postgres, Runtime service.
//!
//! Windows install ships `centre-runtime` sidecar + optional `resources/pgsql`. Manager ensures
//! the stack is healthy on launch so ICT only links Cloud and downloads exams.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use serde_json::{json, Value};

#[cfg(windows)]
const SERVICE_NAME: &str = "CBTCentreRuntime";
const PG_PORT: u16 = 5433;
const PG_USER: &str = "cbt";
const PG_PASSWORD: &str = "cbt_centre_local";
const PG_DB: &str = "cbt_centre";
const ADMIN_TOKEN_DEFAULT: &str = "dev-admin-token-change-me";

#[derive(Debug, Clone)]
pub struct CentrePaths {
    pub program_data: PathBuf,
    pub data_dir: PathBuf,
    pub pg_data: PathBuf,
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
            pg_data: root.join("pgdata"),
            runtime_env: root.join("runtime.env"),
            log_dir: root.join("logs"),
        }
    }
}

fn resource_dir() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let res = dir.join("resources");
            if res.is_dir() {
                return Some(res);
            }
            // Dev: src-tauri/resources next to target
            let cand = dir
                .join("../../../centre/apps/centre-manager/src-tauri/resources")
                .canonicalize()
                .ok();
            if let Some(p) = cand {
                if p.is_dir() {
                    return Some(p);
                }
            }
        }
    }
    None
}

fn pgsql_bin_dir() -> Option<PathBuf> {
    let res = resource_dir()?;
    let candidates = [
        res.join("pgsql").join("bin"),
        res.join("pgsql").join("pgsql").join("bin"),
    ];
    candidates.into_iter().find(|p| p.join("pg_ctl.exe").is_file() || p.join("pg_ctl").is_file())
}

fn pg_tool(name: &str) -> Option<PathBuf> {
    let bin = pgsql_bin_dir()?;
    let windows = bin.join(format!("{name}.exe"));
    if windows.is_file() {
        return Some(windows);
    }
    let unix = bin.join(name);
    if unix.is_file() {
        return Some(unix);
    }
    None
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
        &paths.pg_data,
        &paths.log_dir,
        &paths.data_dir.join("sync"),
        &paths.data_dir.join("backups"),
        &paths.data_dir.join("attendance"),
    ] {
        fs::create_dir_all(d).map_err(|e| format!("create {}: {e}", d.display()))?;
    }
    Ok(())
}

fn write_runtime_env(paths: &CentrePaths) -> Result<(), String> {
    let database_url = format!(
        "postgres://{PG_USER}:{PG_PASSWORD}@127.0.0.1:{PG_PORT}/{PG_DB}"
    );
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

fn run_cmd(bin: &Path, args: &[&str], env_extra: &[(&str, String)]) -> Result<String, String> {
    let mut cmd = Command::new(bin);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in env_extra {
        cmd.env(k, v);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("{} {}: {e}", bin.display(), args.join(" ")))?;
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    if !out.status.success() {
        return Err(format!(
            "{} {} failed: {stderr}{stdout}",
            bin.display(),
            args.join(" ")
        ));
    }
    Ok(format!("{stdout}{stderr}"))
}

fn pg_is_ready() -> bool {
    let Some(bin) = pg_tool("pg_isready") else {
        return false;
    };
    run_cmd(
        &bin,
        &[
            "-h",
            "127.0.0.1",
            "-p",
            &PG_PORT.to_string(),
            "-U",
            PG_USER,
            "-d",
            PG_DB,
        ],
        &[("PGPASSWORD", PG_PASSWORD.into())],
    )
    .is_ok()
}

fn ensure_postgres(paths: &CentrePaths) -> Result<Value, String> {
    let Some(pg_ctl) = pg_tool("pg_ctl") else {
        return Ok(json!({
            "bundled": false,
            "running": false,
            "note": "Portable PostgreSQL not bundled; using system DATABASE_URL if Runtime is already configured.",
        }));
    };

    let initdb = pg_tool("initdb").ok_or_else(|| "initdb missing from portable pgsql".to_string())?;
    let psql = pg_tool("psql").ok_or_else(|| "psql missing from portable pgsql".to_string())?;

    let pg_version = paths.pg_data.join("PG_VERSION");
    if !pg_version.is_file() {
        // Fresh cluster
        let _ = fs::remove_dir_all(&paths.pg_data);
        fs::create_dir_all(&paths.pg_data).map_err(|e| e.to_string())?;
        run_cmd(
            &initdb,
            &[
                "-D",
                paths.pg_data.to_str().unwrap_or("."),
                "-U",
                "postgres",
                "-A",
                "trust",
                "--locale=C",
                "--encoding=UTF8",
            ],
            &[],
        )?;

        // Listen only on localhost; custom port
        let conf = paths.pg_data.join("postgresql.conf");
        let mut conf_body = fs::read_to_string(&conf).unwrap_or_default();
        conf_body.push_str(&format!(
            "\nlisten_addresses = '127.0.0.1'\nport = {PG_PORT}\n"
        ));
        fs::write(&conf, conf_body).map_err(|e| e.to_string())?;
    }

    if !pg_is_ready() {
        let log = paths.log_dir.join("postgres.log");
        let _ = run_cmd(
            &pg_ctl,
            &[
                "start",
                "-D",
                paths.pg_data.to_str().unwrap_or("."),
                "-l",
                log.to_str().unwrap_or("postgres.log"),
                "-w",
            ],
            &[],
        );
        // Wait briefly for ready (trust auth as postgres superuser)
        for _ in 0..20 {
            if let Some(ready) = pg_tool("pg_isready") {
                if run_cmd(
                    &ready,
                    &["-h", "127.0.0.1", "-p", &PG_PORT.to_string()],
                    &[],
                )
                .is_ok()
                {
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    // Ensure role + database (idempotent)
    let _ = run_cmd(
        &psql,
        &[
            "-h",
            "127.0.0.1",
            "-p",
            &PG_PORT.to_string(),
            "-U",
            "postgres",
            "-d",
            "postgres",
            "-v",
            "ON_ERROR_STOP=1",
            "-c",
            &format!(
                "DO $$ BEGIN \
                   IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = '{PG_USER}') THEN \
                     CREATE ROLE {PG_USER} LOGIN PASSWORD '{PG_PASSWORD}'; \
                   END IF; \
                 END $$; \
                 SELECT 'ok' WHERE EXISTS (SELECT FROM pg_database WHERE datname = '{PG_DB}') \
                 UNION ALL \
                 SELECT NULL WHERE NOT EXISTS (SELECT FROM pg_database WHERE datname = '{PG_DB}');"
            ),
        ],
        &[],
    );

    // Create DB if missing
    let exists = run_cmd(
        &psql,
        &[
            "-h",
            "127.0.0.1",
            "-p",
            &PG_PORT.to_string(),
            "-U",
            "postgres",
            "-d",
            "postgres",
            "-tAc",
            &format!("SELECT 1 FROM pg_database WHERE datname='{PG_DB}'"),
        ],
        &[],
    )
    .unwrap_or_default();
    if !exists.contains('1') {
        run_cmd(
            &psql,
            &[
                "-h",
                "127.0.0.1",
                "-p",
                &PG_PORT.to_string(),
                "-U",
                "postgres",
                "-d",
                "postgres",
                "-c",
                &format!("CREATE DATABASE {PG_DB} OWNER {PG_USER};"),
            ],
            &[],
        )?;
    }

    Ok(json!({
        "bundled": true,
        "running": true,
        "port": PG_PORT,
        "database": PG_DB,
        "data_dir": paths.pg_data.display().to_string(),
    }))
}

#[cfg(windows)]
fn service_running() -> bool {
    let out = Command::new("sc")
        .args(["query", SERVICE_NAME])
        .output();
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

/// Ensure ProgramData, portable Postgres (if bundled), runtime.env, and Runtime are up.
pub async fn ensure_stack() -> Result<Value, String> {
    let paths = CentrePaths::resolve();
    ensure_dirs(&paths)?;
    write_runtime_env(&paths)?;

    let pg = ensure_postgres(&paths).unwrap_or_else(|e| {
        json!({
            "bundled": pgsql_bin_dir().is_some(),
            "running": false,
            "error": e,
        })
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
            "postgres": pg,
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
        "postgres": pg,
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
            "pg_data": paths.pg_data.display().to_string(),
        },
        "pgsql_bundled": pgsql_bin_dir().is_some(),
        "runtime_binary": resolve_runtime_binary().ok().map(|p| p.display().to_string()),
        "service_running": service_running(),
    })
}

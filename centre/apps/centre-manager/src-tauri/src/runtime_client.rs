//! HTTP client from Centre Manager → Centre Runtime (localhost admin API).
//! Also launches a local Runtime process when none is listening.

use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeEndpoints {
    pub base_url: String,
    pub admin_token_configured: bool,
}

fn base_url() -> String {
    std::env::var("CENTRE_RUNTIME_URL").unwrap_or_else(|_| "http://127.0.0.1:9080".into())
}

fn admin_token() -> String {
    std::env::var("CENTRE_ADMIN_TOKEN")
        .or_else(|_| std::env::var("ADMIN_TOKEN"))
        .unwrap_or_else(|_| "dev-admin-token-change-me".into())
}

pub fn endpoints() -> RuntimeEndpoints {
    let token = admin_token();
    RuntimeEndpoints {
        base_url: base_url(),
        admin_token_configured: !token.is_empty(),
    }
}

async fn client() -> Result<reqwest::Client, String> {
    // Sync status probes Master (/me); keep headroom above a slow heartbeat.
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())
}

pub async fn health() -> Result<String, String> {
    let url = format!("{}/v1/health", base_url());
    let res = client()
        .await?
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Runtime unreachable: {e}"))?;
    if !res.status().is_success() {
        return Err(format!("health HTTP {}", res.status()));
    }
    res.text().await.map_err(|e| e.to_string())
}

pub async fn status() -> Result<Value, String> {
    let url = format!("{}/v1/status", base_url());
    let res = client()
        .await?
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Runtime unreachable: {e}"))?;
    if !res.status().is_success() {
        return Err(format!("status HTTP {}", res.status()));
    }
    res.json().await.map_err(|e| e.to_string())
}

pub async fn ready() -> Result<Value, String> {
    let url = format!("{}/v1/ready", base_url());
    let res = client()
        .await?
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Runtime unreachable: {e}"))?;
    let status = res.status();
    let body: Value = res.json().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(format!("not ready (HTTP {status}): {body}"));
    }
    Ok(body)
}

pub async fn admin_overview() -> Result<Value, String> {
    admin_get("/v1/admin/runtime").await
}

pub async fn runtime_restart() -> Result<Value, String> {
    admin_post("/v1/admin/runtime/restart", &serde_json::json!({})).await
}

/// Start Centre Runtime locally when nothing is listening on the admin URL.
pub async fn runtime_start() -> Result<Value, String> {
    if health().await.is_ok() {
        return Ok(json!({
            "starting": false,
            "already_running": true,
            "message": "Exam service is already running.",
        }));
    }

    let (bin, workspace_root) = resolve_runtime_binary()?;
    let mut cmd = std::process::Command::new(&bin);
    cmd.arg("run")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    if let Some(root) = workspace_root.as_ref() {
        cmd.current_dir(root);
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x00000200;
        const DETACHED_PROCESS: u32 = 0x00000008;
        cmd.creation_flags(CREATE_NEW_PROCESS_GROUP | DETACHED_PROCESS);
    }

    let child = cmd.spawn().map_err(|e| {
        format!(
            "Could not start exam service ({bin}): {e}. Build centre-runtime or set CENTRE_RUNTIME_BIN.",
            bin = bin.display()
        )
    })?;

    Ok(json!({
        "starting": true,
        "already_running": false,
        "pid": child.id(),
        "path": bin.display().to_string(),
        "message": "Starting exam service…",
    }))
}

fn runtime_bin_name() -> &'static str {
    if cfg!(windows) {
        "centre-runtime.exe"
    } else {
        "centre-runtime"
    }
}

fn resolve_runtime_binary() -> Result<(PathBuf, Option<PathBuf>), String> {
    if let Ok(explicit) = std::env::var("CENTRE_RUNTIME_BIN") {
        let path = PathBuf::from(explicit.trim());
        if path.is_file() {
            let root = workspace_root_for_binary(&path);
            return Ok((path, root));
        }
        return Err(format!(
            "CENTRE_RUNTIME_BIN is set but not a file: {}",
            path.display()
        ));
    }

    let name = runtime_bin_name();

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let sibling = dir.join(name);
            if sibling.is_file() {
                return Ok((sibling, None));
            }
        }
    }

    let mut search_roots: Vec<PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        search_roots.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors() {
            search_roots.push(ancestor.to_path_buf());
        }
    }

    for root in search_roots {
        for profile in ["debug", "release"] {
            let candidate = root.join("target").join(profile).join(name);
            if candidate.is_file() {
                let workspace = candidate
                    .parent() // profile
                    .and_then(|p| p.parent()) // target
                    .and_then(|p| p.parent()) // workspace root
                    .map(|p| p.to_path_buf());
                return Ok((candidate, workspace));
            }
        }
        // Walk upward from this root as well (e.g. Manager cwd inside apps/).
        for ancestor in root.ancestors().take(8) {
            for profile in ["debug", "release"] {
                let candidate = ancestor.join("target").join(profile).join(name);
                if candidate.is_file() {
                    return Ok((candidate, Some(ancestor.to_path_buf())));
                }
            }
        }
    }

    if let Some(from_path) = find_in_path(name) {
        return Ok((from_path, None));
    }

    Err(format!(
        "Could not find {name}. Build it (`cargo build -p centre-runtime`) or set CENTRE_RUNTIME_BIN to the binary path."
    ))
}

fn workspace_root_for_binary(bin: &Path) -> Option<PathBuf> {
    // …/target/{debug|release}/centre-runtime → workspace root
    let parent = bin.parent()?;
    let profile = parent.file_name()?.to_str()?;
    if profile != "debug" && profile != "release" {
        return None;
    }
    let target = parent.parent()?;
    if target.file_name()?.to_str()? != "target" {
        return None;
    }
    target.parent().map(|p| p.to_path_buf())
}

fn find_in_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Public Runtime GET (no admin bearer) — used for desktop update checks.
pub async fn public_get(path: &str) -> Result<Value, String> {
    let url = format!("{}{path}", base_url());
    let res = client()
        .await?
        .get(url)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| format!("Runtime unreachable: {e}"))?;
    let status = res.status();
    let body: Value = res.json().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(format!("GET {path} HTTP {status}: {body}"));
    }
    Ok(body)
}

pub async fn check_desktop_update(app: &str, current: &str) -> Result<Value, String> {
    let path = format!(
        "/v1/updates/{}?current={}",
        app,
        urlencoding_simple(current)
    );
    public_get(&path).await
}

fn urlencoding_simple(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

async fn admin_get(path: &str) -> Result<Value, String> {
    let url = format!("{}{path}", base_url());
    let res = client()
        .await?
        .get(url)
        .bearer_auth(admin_token())
        .send()
        .await
        .map_err(|e| format!("Runtime unreachable: {e}"))?;
    let status = res.status();
    let body: Value = res.json().await.map_err(|e| e.to_string())?;
    if status.as_u16() == 401 {
        return Err("AdminBearer rejected — check CENTRE_ADMIN_TOKEN / ADMIN_TOKEN".into());
    }
    if !status.is_success() {
        return Err(format!("admin GET {path} HTTP {status}: {body}"));
    }
    Ok(body)
}

async fn admin_post(path: &str, body: &Value) -> Result<Value, String> {
    admin_send(reqwest::Method::POST, path, Some(body)).await
}

async fn admin_put(path: &str, body: &Value) -> Result<Value, String> {
    admin_send(reqwest::Method::PUT, path, Some(body)).await
}

async fn admin_delete(path: &str) -> Result<Value, String> {
    admin_send(reqwest::Method::DELETE, path, None).await
}

async fn admin_send(method: reqwest::Method, path: &str, body: Option<&Value>) -> Result<Value, String> {
    let url = format!("{}{path}", base_url());
    let mut req = client()
        .await?
        .request(method, url)
        .bearer_auth(admin_token());
    if let Some(body) = body {
        req = req.json(body);
    }
    let res = req
        .send()
        .await
        .map_err(|e| format!("Runtime unreachable: {e}"))?;
    let status = res.status();
    let raw = res.text().await.map_err(|e| e.to_string())?;
    let body: Value = serde_json::from_str(&raw).unwrap_or_else(|_| json!({ "raw": raw }));
    if status.as_u16() == 401 {
        return Err("AdminBearer rejected — check CENTRE_ADMIN_TOKEN / ADMIN_TOKEN".into());
    }
    if status.as_u16() == 404 {
        return Err(format!(
            "Runtime does not support {path} yet — restart centre-runtime with the latest build"
        ));
    }
    if !status.is_success() {
        let message = body
            .pointer("/error/message")
            .and_then(|v| v.as_str())
            .or_else(|| body.get("raw").and_then(|v| v.as_str()))
            .unwrap_or("request failed");
        return Err(format!("{message} (HTTP {status})"));
    }
    Ok(body)
}

pub async fn network_interfaces() -> Result<Value, String> {
    admin_get("/v1/admin/network/interfaces").await
}

pub async fn network_diagnostics() -> Result<Value, String> {
    admin_get("/v1/admin/network/diagnostics").await
}

pub async fn network_discovery() -> Result<Value, String> {
    admin_get("/v1/admin/network/discovery").await
}

pub async fn network_firewall() -> Result<Value, String> {
    admin_get("/v1/admin/network/firewall").await
}

pub async fn network_plan() -> Result<Value, String> {
    admin_get("/v1/admin/network/plan").await
}

pub async fn network_validate(intent: Value) -> Result<Value, String> {
    admin_post(
        "/v1/admin/network/validate",
        &serde_json::json!({ "intent": intent }),
    )
    .await
}

pub async fn network_apply(intent: Value, confirmation_token: String) -> Result<Value, String> {
    admin_post(
        "/v1/admin/network/apply",
        &serde_json::json!({
            "intent": intent,
            "confirmation_token": confirmation_token,
        }),
    )
    .await
}

pub async fn sync_status() -> Result<Value, String> {
    admin_get("/v1/admin/sync/status").await
}

pub async fn sync_credentials_get() -> Result<Value, String> {
    admin_get("/v1/admin/sync/credentials").await
}

pub async fn sync_credentials_put(body: Value) -> Result<Value, String> {
    admin_put("/v1/admin/sync/credentials", &body).await
}

pub async fn sync_credentials_clear() -> Result<Value, String> {
    admin_delete("/v1/admin/sync/credentials").await
}

pub async fn sync_pull(reset_attempts: bool) -> Result<Value, String> {
    admin_post(
        "/v1/admin/sync/pull",
        &serde_json::json!({ "reset_attempts": reset_attempts }),
    )
    .await
}

pub async fn sync_push() -> Result<Value, String> {
    admin_post("/v1/admin/sync/push", &serde_json::json!({})).await
}

pub async fn sync_packages() -> Result<Value, String> {
    admin_get("/v1/admin/sync/packages").await
}

pub async fn sync_outbound() -> Result<Value, String> {
    admin_get("/v1/admin/sync/outbound").await
}

pub async fn sync_history() -> Result<Value, String> {
    admin_get("/v1/admin/sync/history").await
}

pub async fn sync_retry(event_id: String) -> Result<Value, String> {
    admin_post(
        &format!("/v1/admin/sync/outbound/{event_id}/retry"),
        &serde_json::json!({}),
    )
    .await
}

pub async fn ops_overview() -> Result<Value, String> {
    admin_get("/v1/admin/ops/overview").await
}

pub async fn exams_list() -> Result<Value, String> {
    admin_get("/v1/admin/exams").await
}

pub async fn exam_readiness(exam_id: String, readiness: String) -> Result<Value, String> {
    admin_post(
        &format!("/v1/admin/exams/{exam_id}/readiness"),
        &serde_json::json!({ "readiness": readiness }),
    )
    .await
}

pub async fn exam_candidates(exam_id: String) -> Result<Value, String> {
    admin_get(&format!("/v1/admin/exams/{exam_id}/candidates")).await
}

pub async fn exam_candidate_action(
    exam_id: String,
    candidate_number: String,
    action: String,
    extra_minutes: Option<i32>,
    note: Option<String>,
) -> Result<Value, String> {
    admin_post(
        &format!("/v1/admin/exams/{exam_id}/candidate-actions"),
        &serde_json::json!({
            "candidate_number": candidate_number,
            "action": action,
            "extra_minutes": extra_minutes,
            "note": note,
        }),
    )
    .await
}

pub async fn exam_candidate_start(exam_id: String, candidate_number: String) -> Result<Value, String> {
    admin_post(
        &format!("/v1/admin/exams/{exam_id}/candidate-start"),
        &serde_json::json!({ "candidate_number": candidate_number }),
    )
    .await
}

pub async fn workstations_list() -> Result<Value, String> {
    admin_get("/v1/admin/workstations").await
}

pub async fn workstation_assign(workstation_id: String, exam_id: Option<String>) -> Result<Value, String> {
    admin_post(
        &format!("/v1/admin/workstations/{workstation_id}/assign"),
        &serde_json::json!({ "exam_id": exam_id }),
    )
    .await
}

pub async fn attendance_list(exam_id: Option<String>) -> Result<Value, String> {
    let path = match exam_id {
        Some(id) if !id.is_empty() => format!("/v1/admin/attendance?exam_id={id}"),
        _ => "/v1/admin/attendance".into(),
    };
    admin_get(&path).await
}

pub async fn attendance_check_in(body: Value) -> Result<Value, String> {
    admin_post("/v1/admin/attendance/check-in", &body).await
}

pub async fn centre_settings_get() -> Result<Value, String> {
    admin_get("/v1/admin/centre-settings").await
}

pub async fn centre_settings_put(body: Value) -> Result<Value, String> {
    admin_put("/v1/admin/centre-settings", &body).await
}

pub async fn hardware_list() -> Result<Value, String> {
    admin_get("/v1/admin/hardware").await
}

pub async fn hardware_register(body: Value) -> Result<Value, String> {
    admin_post("/v1/admin/hardware", &body).await
}

pub async fn hardware_diagnose(device_id: String, status: String) -> Result<Value, String> {
    admin_post(
        &format!("/v1/admin/hardware/{device_id}/diagnose"),
        &serde_json::json!({ "status": status }),
    )
    .await
}

pub async fn incidents_list(exam_id: Option<String>, status: Option<String>) -> Result<Value, String> {
    let mut path = "/v1/admin/incidents".to_string();
    let mut qs = Vec::new();
    if let Some(id) = exam_id.filter(|s| !s.is_empty()) {
        qs.push(format!("exam_id={id}"));
    }
    if let Some(st) = status.filter(|s| !s.is_empty()) {
        qs.push(format!("status={st}"));
    }
    if !qs.is_empty() {
        path.push('?');
        path.push_str(&qs.join("&"));
    }
    admin_get(&path).await
}

pub async fn incidents_create(body: Value) -> Result<Value, String> {
    admin_post("/v1/admin/incidents", &body).await
}

pub async fn incidents_resolve(
    incident_id: String,
    resolution_notes: Option<String>,
    resolved_by: Option<String>,
) -> Result<Value, String> {
    admin_post(
        &format!("/v1/admin/incidents/{incident_id}/resolve"),
        &serde_json::json!({
            "resolution_notes": resolution_notes,
            "resolved_by": resolved_by,
        }),
    )
    .await
}

async fn admin_client_long() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| e.to_string())
}

async fn admin_send_long(
    method: reqwest::Method,
    path: &str,
    body: Option<&Value>,
) -> Result<Value, String> {
    let url = format!("{}{path}", base_url());
    let mut req = admin_client_long()
        .await?
        .request(method, url)
        .bearer_auth(admin_token());
    if let Some(body) = body {
        req = req.json(body);
    }
    let res = req
        .send()
        .await
        .map_err(|e| format!("Runtime unreachable: {e}"))?;
    let status = res.status();
    let raw = res.text().await.map_err(|e| e.to_string())?;
    let body: Value = serde_json::from_str(&raw).unwrap_or_else(|_| json!({ "raw": raw }));
    if status.as_u16() == 401 {
        return Err("AdminBearer rejected — check CENTRE_ADMIN_TOKEN / ADMIN_TOKEN".into());
    }
    if status.as_u16() == 404 {
        return Err(format!(
            "Runtime does not support {path} yet — restart centre-runtime with the latest build"
        ));
    }
    if !status.is_success() {
        let message = body
            .pointer("/error/message")
            .and_then(|v| v.as_str())
            .or_else(|| body.get("raw").and_then(|v| v.as_str()))
            .unwrap_or("request failed");
        return Err(format!("{message} (HTTP {status})"));
    }
    Ok(body)
}

pub async fn backup_status() -> Result<Value, String> {
    admin_get("/v1/admin/backup/status").await
}

pub async fn backup_list() -> Result<Value, String> {
    admin_get("/v1/admin/backup").await
}

pub async fn backup_create(notes: Option<String>) -> Result<Value, String> {
    admin_send_long(
        reqwest::Method::POST,
        "/v1/admin/backup",
        Some(&json!({ "notes": notes })),
    )
    .await
}

pub async fn backup_delete(id: String) -> Result<Value, String> {
    admin_delete(&format!("/v1/admin/backup/{id}")).await
}

pub async fn backup_restore(id: String) -> Result<Value, String> {
    admin_send_long(
        reqwest::Method::POST,
        &format!("/v1/admin/backup/{id}/restore"),
        Some(&json!({ "confirm": true })),
    )
    .await
}

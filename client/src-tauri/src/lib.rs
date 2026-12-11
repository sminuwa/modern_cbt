mod config;
mod discovery;
mod queue;
mod runtime;

use config::{load_config, save_config, ClientConfig};
use discovery::{discover_http, discover_udp, DiscoveredCentre};
use serde_json::Value;
use tauri::Window;

#[tauri::command]
fn app_info() -> Result<Value, String> {
    let cfg = load_config()?;
    Ok(serde_json::json!({
        "name": "CBT Candidate Client",
        "version": env!("CARGO_PKG_VERSION"),
        "phase": "14",
        "device_id": cfg.device_id,
        "display_name": cfg.display_name,
        "runtime_base_url": cfg.runtime_base_url,
        "registered": cfg.registered,
        "centre_name": cfg.centre_name,
    }))
}

#[tauri::command]
fn get_config() -> Result<ClientConfig, String> {
    load_config()
}

#[tauri::command]
fn save_client_config(mut cfg: ClientConfig) -> Result<ClientConfig, String> {
    if cfg.device_id.trim().is_empty() {
        cfg.device_id = uuid::Uuid::new_v4().to_string();
    }
    if cfg.display_name.trim().is_empty() {
        cfg.display_name = "Exam-PC".into();
    }
    save_config(&cfg)?;
    Ok(cfg)
}

#[tauri::command]
fn discover_centres(timeout_ms: Option<u64>) -> Result<Vec<DiscoveredCentre>, String> {
    discover_udp(timeout_ms.unwrap_or(1200))
}

#[tauri::command]
async fn probe_runtime(base_url: String) -> Result<DiscoveredCentre, String> {
    discover_http(&base_url).await
}

#[tauri::command]
async fn ensure_centre(base_url: Option<String>) -> Result<Value, String> {
    let mut cfg = load_config()?;
    if let Some(url) = base_url {
        let url = url.trim();
        if !url.is_empty() {
            cfg.runtime_base_url = url.trim_end_matches('/').to_string();
        }
    }
    // Prefer LAN discovery when URL still looks like localhost default.
    if cfg.runtime_base_url.contains("127.0.0.1") || cfg.runtime_base_url.contains("localhost") {
        if let Ok(found) = discover_udp(1200) {
            if let Some(first) = found.first() {
                cfg.runtime_base_url = first.base_url.clone();
                cfg.centre_name = Some(first.centre_name.clone());
                cfg.identity_fingerprint = Some(first.identity_fingerprint.clone());
            }
        }
    }
    let beacon = discover_http(&cfg.runtime_base_url).await?;
    cfg.centre_name = Some(beacon.centre_name.clone());
    cfg.identity_fingerprint = Some(beacon.identity_fingerprint.clone());
    runtime::health(&cfg).await?;
    // Soft register without requiring a centre join secret.
    cfg.join_token.clear();
    let _ = runtime::register_workstation(&cfg).await;
    cfg.registered = true;
    save_config(&cfg)?;
    Ok(serde_json::json!({
        "config": cfg,
        "centre": beacon,
    }))
}

#[tauri::command]
async fn connect_and_register(
    base_url: String,
    join_token: String,
    display_name: Option<String>,
) -> Result<Value, String> {
    let mut cfg = load_config()?;
    cfg.runtime_base_url = base_url.trim_end_matches('/').to_string();
    cfg.join_token = join_token;
    if let Some(name) = display_name {
        if !name.trim().is_empty() {
            cfg.display_name = name;
        }
    }
    let beacon = discover_http(&cfg.runtime_base_url).await?;
    cfg.centre_name = Some(beacon.centre_name.clone());
    cfg.identity_fingerprint = Some(beacon.identity_fingerprint.clone());
    runtime::health(&cfg).await?;
    let reg = runtime::register_workstation(&cfg).await?;
    cfg.registered = true;
    save_config(&cfg)?;
    Ok(serde_json::json!({
        "config": cfg,
        "centre": beacon,
        "workstation": reg.get("data").cloned().unwrap_or(reg),
    }))
}

#[tauri::command]
async fn heartbeat() -> Result<Value, String> {
    let cfg = load_config()?;
    runtime::heartbeat(&cfg).await
}

#[tauri::command]
async fn ping_runtime() -> Result<Value, String> {
    let cfg = load_config()?;
    runtime::ping(&cfg).await?;
    Ok(serde_json::json!({ "ok": true }))
}

#[tauri::command]
async fn candidate_login(candidate_number: String, password: String) -> Result<Value, String> {
    let mut cfg = load_config()?;
    // Ensure we have a live centre before login (discover if needed).
    if !cfg.registered || cfg.runtime_base_url.is_empty() {
        let ensured = ensure_centre(None).await?;
        if let Some(c) = ensured.get("config") {
            cfg = serde_json::from_value(c.clone()).map_err(|e| e.to_string())?;
        }
    }
    runtime::login(&cfg, &candidate_number, &password).await
}

#[tauri::command]
async fn start_exam(package_id: String, candidate_number: String) -> Result<Value, String> {
    let cfg = load_config()?;
    runtime::start_exam(&cfg, &package_id, &candidate_number).await
}

#[tauri::command]
async fn save_answers(
    package_id: String,
    candidate_number: String,
    answers: Value,
) -> Result<Value, String> {
    let cfg = load_config()?;
    let event_id = uuid::Uuid::new_v4().to_string();
    let _ = queue::enqueue_local(
        "answers",
        &package_id,
        &serde_json::json!({
            "candidate_number": candidate_number,
            "answers": answers,
            "client_event_id": event_id,
        }),
    )?;
    match runtime::save_answers(&cfg, &package_id, &candidate_number, &event_id, answers).await {
        Ok(v) => {
            let _ = queue::ack_local(&event_id);
            Ok(v)
        }
        Err(e) => Err(format!("{e} (queued locally as {event_id})")),
    }
}

#[tauri::command]
async fn submit_exam(
    package_id: String,
    candidate_number: String,
    answers: Value,
) -> Result<Value, String> {
    let cfg = load_config()?;
    let event_id = uuid::Uuid::new_v4().to_string();
    let _ = queue::enqueue_local(
        "submit",
        &package_id,
        &serde_json::json!({
            "candidate_number": candidate_number,
            "answers": answers,
            "client_event_id": event_id,
        }),
    )?;
    match runtime::submit_exam(&cfg, &package_id, &candidate_number, &event_id, answers).await
    {
        Ok(v) => {
            let _ = queue::ack_local(&event_id);
            Ok(v)
        }
        Err(e) => Err(format!("{e} (queued locally as {event_id})")),
    }
}

#[tauri::command]
async fn record_attendance(
    package_id: String,
    candidate_number: String,
    candidate_name: Option<String>,
    camera_status: String,
    photo_base64: Option<String>,
    photo_content_type: Option<String>,
) -> Result<Value, String> {
    let cfg = load_config()?;
    runtime::record_attendance(
        &cfg,
        &package_id,
        &candidate_number,
        candidate_name.as_deref(),
        &camera_status,
        photo_base64.as_deref(),
        photo_content_type.as_deref(),
    )
    .await
}

#[tauri::command]
fn pending_queue() -> Result<Vec<Value>, String> {
    queue::list_pending()
}

/// Enter kiosk-style exam chrome without native macOS fullscreen Spaces.
/// Native `set_fullscreen(true)` + later `set_decorations` can abort with
/// NSGenericException on recent macOS (“quit unexpectedly”).
#[tauri::command]
fn enter_exam_mode(window: Window) -> Result<(), String> {
    let _ = window.set_always_on_top(true);
    let _ = window.set_decorations(false);
    #[cfg(target_os = "macos")]
    {
        // Borderless maximized window — avoids AppKit fullscreen Space crashes.
        let _ = window.maximize();
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = window.set_fullscreen(true);
    }
    Ok(())
}

/// Drop floating / fullscreen chrome. Do not restore decorations in the same
/// tick as exiting native fullscreen — that race crashes macOS AppKit.
#[tauri::command]
fn exit_exam_mode(window: Window) -> Result<(), String> {
    let _ = window.set_always_on_top(false);
    let is_fs = window.is_fullscreen().unwrap_or(false);
    if is_fs {
        let _ = window.set_fullscreen(false);
        // Decorations restored later via `restore_window_chrome`.
    } else {
        let _ = window.unmaximize();
        let _ = window.set_decorations(true);
    }
    Ok(())
}

/// Safe second-step restore after fullscreen exit has settled.
#[tauri::command]
fn restore_window_chrome(window: Window) -> Result<(), String> {
    if window.is_fullscreen().unwrap_or(false) {
        return Ok(());
    }
    let _ = window.set_always_on_top(false);
    let _ = window.set_decorations(true);
    let _ = window.unmaximize();
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            app_info,
            get_config,
            save_client_config,
            discover_centres,
            probe_runtime,
            ensure_centre,
            connect_and_register,
            heartbeat,
            ping_runtime,
            candidate_login,
            start_exam,
            save_answers,
            submit_exam,
            record_attendance,
            pending_queue,
            enter_exam_mode,
            exit_exam_mode,
            restore_window_chrome,
        ])
        .run(tauri::generate_context!())
        .expect("error while running candidate client");
}

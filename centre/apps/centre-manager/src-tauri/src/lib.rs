mod centre_stack;
mod runtime_client;

use cbt_common::EntityId;
use serde_json::{json, Value};
use tauri::Manager;
use tauri_plugin_updater::UpdaterExt;

#[tauri::command]
fn app_info() -> Value {
    serde_json::json!({
        "name": "CBT Centre Manager",
        "version": env!("CARGO_PKG_VERSION"),
        "instance_id": EntityId::new().0.to_string(),
        "phase": "13",
        "note": "Closing this app must never stop Centre Runtime.",
    })
}

#[tauri::command]
async fn check_desktop_update() -> Result<Value, String> {
    let body = runtime_client::check_desktop_update(
        "centre-manager",
        env!("CARGO_PKG_VERSION"),
    )
    .await?;
    let mut data = body.get("data").cloned().unwrap_or(body);
    if let Some(obj) = data.as_object_mut() {
        let endpoints = runtime_client::endpoints();
        let base = endpoints.base_url.trim_end_matches('/');
        let current = env!("CARGO_PKG_VERSION");
        obj.insert(
            "silent_endpoint".into(),
            json!(format!(
                "{base}/v1/updates/centre-manager/tauri?current={current}"
            )),
        );
    }
    Ok(data)
}

/// Download + install a signed update from a Tauri updater JSON endpoint (silent/passive).
#[tauri::command]
async fn silent_update_install(app: tauri::AppHandle, endpoint: String) -> Result<Value, String> {
    let url = endpoint
        .parse::<url::Url>()
        .map_err(|e| format!("Invalid update endpoint: {e}"))?;
    let updater = app
        .updater_builder()
        .endpoints(vec![url])
        .map_err(|e| e.to_string())?
        .version_comparator(|current, remote| remote.version > current)
        .build()
        .map_err(|e| e.to_string())?;

    let Some(update) = updater.check().await.map_err(|e| e.to_string())? else {
        return Ok(json!({
            "installed": false,
            "reason": "no_update",
        }));
    };

    let version = update.version.clone();
    update
        .download_and_install(|_chunk_len, _content_len| {}, || {})
        .await
        .map_err(|e| e.to_string())?;

    Ok(json!({
        "installed": true,
        "version": version,
        "relaunch_needed": true,
    }))
}

#[tauri::command]
fn runtime_endpoints() -> runtime_client::RuntimeEndpoints {
    runtime_client::endpoints()
}

#[tauri::command]
async fn runtime_health() -> Result<String, String> {
    runtime_client::health().await
}

#[tauri::command]
async fn runtime_status() -> Result<Value, String> {
    runtime_client::status().await
}

#[tauri::command]
async fn runtime_ready() -> Result<Value, String> {
    runtime_client::ready().await
}

#[tauri::command]
async fn runtime_admin() -> Result<Value, String> {
    runtime_client::admin_overview().await
}

#[tauri::command]
async fn runtime_restart() -> Result<Value, String> {
    runtime_client::runtime_restart().await
}

#[tauri::command]
async fn runtime_start() -> Result<Value, String> {
    runtime_client::runtime_start().await
}

/// Ensure ProgramData, portable Postgres (if bundled), runtime.env, and Runtime service/process.
#[tauri::command]
async fn ensure_centre_stack() -> Result<Value, String> {
    centre_stack::ensure_stack().await
}

#[tauri::command]
fn centre_stack_status() -> Value {
    centre_stack::stack_status()
}

#[tauri::command]
async fn network_interfaces() -> Result<Value, String> {
    runtime_client::network_interfaces().await
}

#[tauri::command]
async fn network_diagnostics() -> Result<Value, String> {
    runtime_client::network_diagnostics().await
}

#[tauri::command]
async fn network_discovery() -> Result<Value, String> {
    runtime_client::network_discovery().await
}

#[tauri::command]
async fn network_firewall() -> Result<Value, String> {
    runtime_client::network_firewall().await
}

#[tauri::command]
async fn network_plan() -> Result<Value, String> {
    runtime_client::network_plan().await
}

#[tauri::command]
async fn network_validate(intent: Value) -> Result<Value, String> {
    runtime_client::network_validate(intent).await
}

#[tauri::command]
async fn network_apply(intent: Value, confirmation_token: String) -> Result<Value, String> {
    runtime_client::network_apply(intent, confirmation_token).await
}

#[tauri::command]
async fn sync_status() -> Result<Value, String> {
    runtime_client::sync_status().await
}

#[tauri::command]
async fn sync_credentials_get() -> Result<Value, String> {
    runtime_client::sync_credentials_get().await
}

#[tauri::command]
async fn sync_credentials_put(body: Value) -> Result<Value, String> {
    runtime_client::sync_credentials_put(body).await
}

#[tauri::command]
async fn sync_credentials_clear() -> Result<Value, String> {
    runtime_client::sync_credentials_clear().await
}

#[tauri::command]
async fn sync_pull(reset_attempts: Option<bool>) -> Result<Value, String> {
    runtime_client::sync_pull(reset_attempts.unwrap_or(false)).await
}

#[tauri::command]
async fn sync_push() -> Result<Value, String> {
    runtime_client::sync_push().await
}

#[tauri::command]
async fn sync_packages() -> Result<Value, String> {
    runtime_client::sync_packages().await
}

#[tauri::command]
async fn sync_outbound() -> Result<Value, String> {
    runtime_client::sync_outbound().await
}

#[tauri::command]
async fn sync_history() -> Result<Value, String> {
    runtime_client::sync_history().await
}

#[tauri::command]
async fn sync_retry(event_id: String) -> Result<Value, String> {
    runtime_client::sync_retry(event_id).await
}

#[tauri::command]
async fn ops_overview() -> Result<Value, String> {
    runtime_client::ops_overview().await
}

#[tauri::command]
async fn exams_list() -> Result<Value, String> {
    runtime_client::exams_list().await
}

#[tauri::command]
async fn exam_readiness(exam_id: String, readiness: String) -> Result<Value, String> {
    runtime_client::exam_readiness(exam_id, readiness).await
}

#[tauri::command]
async fn exam_candidates(exam_id: String) -> Result<Value, String> {
    runtime_client::exam_candidates(exam_id).await
}

#[tauri::command]
async fn exam_candidate_action(
    exam_id: String,
    candidate_number: String,
    action: String,
    extra_minutes: Option<i32>,
    note: Option<String>,
) -> Result<Value, String> {
    runtime_client::exam_candidate_action(exam_id, candidate_number, action, extra_minutes, note)
        .await
}

#[tauri::command]
async fn exam_candidate_start(exam_id: String, candidate_number: String) -> Result<Value, String> {
    runtime_client::exam_candidate_start(exam_id, candidate_number).await
}

#[tauri::command]
async fn workstations_list() -> Result<Value, String> {
    runtime_client::workstations_list().await
}

#[tauri::command]
async fn workstation_assign(workstation_id: String, exam_id: Option<String>) -> Result<Value, String> {
    runtime_client::workstation_assign(workstation_id, exam_id).await
}

#[tauri::command]
async fn attendance_list(exam_id: Option<String>) -> Result<Value, String> {
    runtime_client::attendance_list(exam_id).await
}

#[tauri::command]
async fn attendance_check_in(body: Value) -> Result<Value, String> {
    runtime_client::attendance_check_in(body).await
}

#[tauri::command]
async fn centre_settings_get() -> Result<Value, String> {
    runtime_client::centre_settings_get().await
}

#[tauri::command]
async fn centre_settings_put(body: Value) -> Result<Value, String> {
    runtime_client::centre_settings_put(body).await
}

#[tauri::command]
async fn hardware_list() -> Result<Value, String> {
    runtime_client::hardware_list().await
}

#[tauri::command]
async fn hardware_register(body: Value) -> Result<Value, String> {
    runtime_client::hardware_register(body).await
}

#[tauri::command]
async fn hardware_diagnose(device_id: String, status: String) -> Result<Value, String> {
    runtime_client::hardware_diagnose(device_id, status).await
}

#[tauri::command]
async fn incidents_list(
    exam_id: Option<String>,
    status: Option<String>,
) -> Result<Value, String> {
    runtime_client::incidents_list(exam_id, status).await
}

#[tauri::command]
async fn incidents_create(body: Value) -> Result<Value, String> {
    runtime_client::incidents_create(body).await
}

#[tauri::command]
async fn incidents_resolve(
    incident_id: String,
    resolution_notes: Option<String>,
    resolved_by: Option<String>,
) -> Result<Value, String> {
    runtime_client::incidents_resolve(incident_id, resolution_notes, resolved_by).await
}

#[tauri::command]
async fn backup_status() -> Result<Value, String> {
    runtime_client::backup_status().await
}

#[tauri::command]
async fn backup_list() -> Result<Value, String> {
    runtime_client::backup_list().await
}

#[tauri::command]
async fn backup_create(notes: Option<String>) -> Result<Value, String> {
    runtime_client::backup_create(notes).await
}

#[tauri::command]
async fn backup_delete(id: String) -> Result<Value, String> {
    runtime_client::backup_delete(id).await
}

#[tauri::command]
async fn backup_restore(id: String) -> Result<Value, String> {
    runtime_client::backup_restore(id).await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    dotenvy::dotenv().ok();
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unmaximize();
                let _ = window.set_fullscreen(true);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_info,
            check_desktop_update,
            silent_update_install,
            runtime_endpoints,
            runtime_health,
            runtime_status,
            runtime_ready,
            runtime_admin,
            runtime_restart,
            runtime_start,
            ensure_centre_stack,
            centre_stack_status,
            network_interfaces,
            network_diagnostics,
            network_discovery,
            network_firewall,
            network_plan,
            network_validate,
            network_apply,
            sync_status,
            sync_credentials_get,
            sync_credentials_put,
            sync_credentials_clear,
            sync_pull,
            sync_push,
            sync_packages,
            sync_outbound,
            sync_history,
            sync_retry,
            ops_overview,
            exams_list,
            exam_readiness,
            exam_candidates,
            exam_candidate_action,
            exam_candidate_start,
            workstations_list,
            workstation_assign,
            attendance_list,
            attendance_check_in,
            centre_settings_get,
            centre_settings_put,
            hardware_list,
            hardware_register,
            hardware_diagnose,
            incidents_list,
            incidents_create,
            incidents_resolve,
            backup_status,
            backup_list,
            backup_create,
            backup_delete,
            backup_restore,
        ])
        .run(tauri::generate_context!())
        .expect("error while running centre manager");
}

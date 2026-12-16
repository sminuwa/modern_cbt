use axum::{
    extract::{Path, State},
    Json,
};
use centre_auth::AdminAuth;
use centre_core::{
    clear_sync_credentials, detect_active_paths, guess_gateway, list_interfaces,
    save_sync_credentials, SyncCredentials,
};
use centre_sync::{
    ensure_package, offered_package_ids, retry_outbound, run_pull, run_push, status_from_store,
    MasterCentreIdentity, MasterSyncClient, SyncClientConfig, SyncStore,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::state::AppState;
use crate::sync_store::CentreSyncStore;

#[derive(Debug, Serialize)]
pub struct SyncStatusResponse {
    pub engine: centre_sync::SyncEngineStatus,
    pub paths: centre_core::ActiveNetworkPaths,
    pub internet_reachable: Option<bool>,
    /// Local LAN hall label.
    pub local_centre_name: String,
    /// Master ExaminationCentre bound to Runtime credentials (null if offline / unset).
    pub cloud_centre: Option<Value>,
    /// Master CentreServer identity for these credentials.
    pub cloud_server: Option<Value>,
    /// Whether Master link credentials are fully set (persisted and/or env).
    pub credentials_configured: bool,
}

#[derive(Debug, Serialize)]
pub struct CredentialsView {
    pub configured: bool,
    pub master_base_url: Option<String>,
    pub centre_client_id: Option<String>,
    /// Never returns the raw secret — only whether one is stored.
    pub has_client_secret: bool,
    pub centre_name: Option<String>,
    pub source: &'static str,
}

#[derive(Debug, Deserialize)]
pub struct CredentialsBody {
    pub master_base_url: String,
    pub centre_client_id: String,
    /// Omit or leave blank to keep the previously stored secret.
    pub centre_client_secret: Option<String>,
}

fn client_from_creds(creds: &SyncCredentials) -> Result<MasterSyncClient, SyncError> {
    let base = creds
        .master_base_url
        .clone()
        .ok_or_else(|| SyncError::msg("MASTER_BASE_URL is not configured"))?;
    let id = creds
        .centre_client_id
        .clone()
        .ok_or_else(|| SyncError::msg("CENTRE_CLIENT_ID is not configured"))?;
    let secret = creds
        .centre_client_secret
        .clone()
        .ok_or_else(|| SyncError::msg("CENTRE_CLIENT_SECRET is not configured"))?;
    MasterSyncClient::new(SyncClientConfig {
        base_url: base,
        client_id: id,
        client_secret: secret,
    })
    .map_err(SyncError::from)
}

fn store_from_state(state: &AppState) -> CentreSyncStore {
    CentreSyncStore::new(state.pool.clone(), state.sync_data_dir.clone().into())
}

pub async fn status(
    _auth: AdminAuth,
    State(state): State<AppState>,
) -> Result<Json<SyncStatusResponse>, SyncError> {
    let creds = state.sync_credentials().await;
    let configured = creds.is_configured();
    let mut internet_reachable = None;
    let mut cloud_centre = None;
    let mut cloud_server = None;
    if let Ok(client) = client_from_creds(&creds) {
        match client.fetch_me().await {
            Ok(identity) => {
                internet_reachable = Some(true);
                let MasterCentreIdentity { centre, server, .. } = identity;
                // Keep hall label + college identity in sync with Master.
                {
                    let mut link = state.link.write().await;
                    let mut stored = link.credentials.clone();
                    let mut dirty = false;
                    if !centre.name.trim().is_empty() && link.centre_name != centre.name {
                        link.centre_name = centre.name.clone();
                        stored.centre_name = Some(centre.name.clone());
                        dirty = true;
                    }
                    let code = Some(centre.code.clone()).filter(|s| !s.trim().is_empty());
                    if stored.centre_code != code {
                        stored.centre_code = code;
                        dirty = true;
                    }
                    if stored.college_name != centre.college_name {
                        stored.college_name = centre.college_name.clone();
                        dirty = true;
                    }
                    if stored.college_code != centre.college_code {
                        stored.college_code = centre.college_code.clone();
                        dirty = true;
                    }
                    if dirty {
                        link.credentials = stored.clone();
                        let _ = save_sync_credentials(&state.centre_data_dir, &stored);
                    }
                }
                cloud_centre = serde_json::to_value(&centre).ok();
                cloud_server = serde_json::to_value(server).ok();
            }
            Err(_) => {
                internet_reachable = Some(false);
            }
        }
    }
    let local_centre_name = state.centre_name().await;
    let interfaces = list_interfaces().unwrap_or_default();
    let paths = detect_active_paths(&interfaces, guess_gateway().as_deref(), internet_reachable);
    let store = store_from_state(&state);
    let engine = status_from_store(&store, creds.master_base_url.as_deref(), configured)
        .await
        .map_err(SyncError::from)?;
    Ok(Json(SyncStatusResponse {
        engine,
        paths,
        internet_reachable,
        local_centre_name,
        cloud_centre,
        cloud_server,
        credentials_configured: configured,
    }))
}

pub async fn credentials_get(
    _auth: AdminAuth,
    State(state): State<AppState>,
) -> Json<CredentialsView> {
    let link = state.link.read().await;
    let creds = &link.credentials;
    let has_file = centre_core::sync_credentials_path(&state.centre_data_dir).exists();
    Json(CredentialsView {
        configured: creds.is_configured(),
        master_base_url: creds.master_base_url.clone(),
        // Admin API is loopback-only; return full client_id so Manager can edit.
        centre_client_id: creds.centre_client_id.clone(),
        has_client_secret: creds
            .centre_client_secret
            .as_ref()
            .map(|s| !s.is_empty())
            .unwrap_or(false),
        centre_name: Some(link.centre_name.clone()).filter(|s| !s.is_empty()),
        source: if has_file { "file" } else { "env" },
    })
}

pub async fn credentials_put(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Json(body): Json<CredentialsBody>,
) -> Result<Json<Value>, SyncError> {
    let master_base_url = body.master_base_url.trim().to_string();
    let centre_client_id = body.centre_client_id.trim().to_string();
    if master_base_url.is_empty() {
        return Err(SyncError::msg("Master URL is required"));
    }
    if centre_client_id.is_empty() {
        return Err(SyncError::msg("Client ID is required"));
    }

    let existing = state.sync_credentials().await;
    let secret = match body.centre_client_secret.as_deref().map(str::trim) {
        Some(s) if !s.is_empty() => s.to_string(),
        _ => existing
            .centre_client_secret
            .clone()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| SyncError::msg("Client secret is required"))?,
    };

    let mut next = SyncCredentials {
        master_base_url: Some(master_base_url),
        centre_client_id: Some(centre_client_id),
        centre_client_secret: Some(secret),
        ..Default::default()
    }
    .normalize();

    // Verify against Master before persisting.
    let client = client_from_creds(&next)?;
    let identity = client
        .fetch_me()
        .await
        .map_err(|e| SyncError::msg(format!("Could not verify with Master: {e}")))?;

    // Hall / college identity always comes from Master — never typed in Manager.
    let master_name = identity.centre.name.trim().to_string();
    if master_name.is_empty() {
        return Err(SyncError::msg(
            "Master returned an empty centre name for these credentials",
        ));
    }
    next.centre_name = Some(master_name.clone());
    next.centre_code = Some(identity.centre.code.clone()).filter(|s| !s.trim().is_empty());
    next.college_name = identity.centre.college_name.clone();
    next.college_code = identity.centre.college_code.clone();

    save_sync_credentials(&state.centre_data_dir, &next).map_err(SyncError::from)?;

    {
        let mut link = state.link.write().await;
        link.centre_name = master_name;
        link.credentials = next.clone();
    }

    Ok(Json(json!({
        "ok": true,
        "configured": true,
        "cloud_centre": identity.centre,
        "cloud_server": identity.server,
        "local_centre_name": state.centre_name().await,
    })))
}

pub async fn credentials_clear(
    _auth: AdminAuth,
    State(state): State<AppState>,
) -> Result<Json<Value>, SyncError> {
    clear_sync_credentials(&state.centre_data_dir).map_err(SyncError::from)?;
    // Fall back to env-only credentials after clearing the file.
    let env_only = SyncCredentials {
        master_base_url: std::env::var("MASTER_BASE_URL")
            .ok()
            .filter(|s| !s.is_empty()),
        centre_client_id: std::env::var("CENTRE_CLIENT_ID")
            .ok()
            .filter(|s| !s.is_empty()),
        centre_client_secret: std::env::var("CENTRE_CLIENT_SECRET")
            .ok()
            .filter(|s| !s.is_empty()),
        ..Default::default()
    }
    .normalize();
    let env_name = std::env::var("CENTRE_NAME").unwrap_or_else(|_| "CBT Examination Centre".into());
    {
        let mut link = state.link.write().await;
        link.credentials = env_only;
        link.centre_name = env_name;
    }
    Ok(Json(json!({
        "ok": true,
        "configured": state.sync_credentials().await.is_configured(),
        "local_centre_name": state.centre_name().await,
    })))
}

#[derive(Debug, Deserialize, Default)]
pub struct PullBody {
    /// When true (Manager “Replace local exams”), clear local sessions/submit
    /// evidence so candidates can sit again. Does not delete outbound To send.
    #[serde(default)]
    pub reset_attempts: bool,
}

pub async fn pull(
    _auth: AdminAuth,
    State(state): State<AppState>,
    body: Option<Json<PullBody>>,
) -> Result<Json<Value>, SyncError> {
    let reset_attempts = body.map(|Json(b)| b.reset_attempts).unwrap_or(false);
    let creds = state.sync_credentials().await;
    let client = client_from_creds(&creds)?;
    let mut store = store_from_state(&state);
    let result = run_pull(&mut store, &client)
        .await
        .map_err(SyncError::from)?;

    let mut packages_ensured = 0u32;
    let mut reconcile = crate::ops::ReconcileResult::default();
    let mut roster_synced = 0u64;
    let mut roster_errors: Vec<String> = Vec::new();
    let mut ensure_errors: Vec<String> = Vec::new();
    let mut attempts_reset_packages = 0u32;

    // Download = reconcile to Cloud's *current* offer (not an append-only cache).
    if result.master_reachable {
        let offered = offered_package_ids(&client)
            .await
            .map_err(SyncError::from)?;
        let key = client.signing_key().await.map_err(SyncError::from)?;
        let local = store.list_packages().await.map_err(SyncError::from)?;
        let local_ids: std::collections::HashSet<String> = local
            .iter()
            .filter_map(|p| {
                p.get("package_id")
                    .and_then(|v| v.as_str())
                    .map(str::to_string)
            })
            .collect();

        for package_id in &offered {
            if local_ids.contains(package_id) {
                continue;
            }
            match ensure_package(&mut store, &client, &key, package_id).await {
                Ok(()) => packages_ensured += 1,
                Err(e) => ensure_errors.push(format!("{package_id}: {e}")),
            }
        }

        reconcile = crate::ops::reconcile_packages_to_offer(&state.pool, &offered)
            .await
            .map_err(SyncError::from)?;
        let _ = crate::ops::sync_exams_from_packages(&state.pool).await;

        for package_id in &reconcile.kept {
            match client.fetch_roster(package_id).await {
                Ok(roster) => {
                    match crate::ops::replace_exam_roster(&state.pool, package_id, &roster).await {
                        Ok(n) => roster_synced += n,
                        Err(e) => roster_errors.push(format!("{package_id}: {e}")),
                    }
                }
                Err(e) => roster_errors.push(format!("{package_id}: {e}")),
            }
        }

        // Kept packages retain the same package_id, so prior submit rows would
        // still block login. Intentional replace clears local attempt state only.
        if reset_attempts {
            attempts_reset_packages = crate::ops::clear_all_local_attempt_evidence(&state.pool)
                .await
                .map_err(SyncError::from)?;
        }
    }

    let mut out = serde_json::to_value(result).unwrap_or(json!({}));
    if let Some(obj) = out.as_object_mut() {
        obj.insert("roster_candidates".into(), json!(roster_synced));
        obj.insert("packages_ensured".into(), json!(packages_ensured));
        obj.insert("packages_offered".into(), json!(reconcile.offered.len()));
        obj.insert("packages_removed".into(), json!(reconcile.removed.len()));
        obj.insert("packages_removed_ids".into(), json!(reconcile.removed));
        obj.insert("packages_kept".into(), json!(reconcile.kept.len()));
        obj.insert(
            "attempts_reset_packages".into(),
            json!(attempts_reset_packages),
        );
        if !roster_errors.is_empty() {
            obj.insert("roster_errors".into(), json!(roster_errors));
        }
        if !ensure_errors.is_empty() {
            obj.insert("ensure_errors".into(), json!(ensure_errors));
        }
    }
    Ok(Json(out))
}

pub async fn push(
    _auth: AdminAuth,
    State(state): State<AppState>,
) -> Result<Json<Value>, SyncError> {
    let creds = state.sync_credentials().await;
    let client = client_from_creds(&creds)?;
    let mut store = store_from_state(&state);
    let result = run_push(&mut store, &client)
        .await
        .map_err(SyncError::from)?;
    Ok(Json(serde_json::to_value(result).unwrap_or(json!({}))))
}

pub async fn packages(
    _auth: AdminAuth,
    State(state): State<AppState>,
) -> Result<Json<Value>, SyncError> {
    let store = store_from_state(&state);
    let data = store.list_packages().await.map_err(SyncError::from)?;
    Ok(Json(json!({ "data": data })))
}

pub async fn outbound(
    _auth: AdminAuth,
    State(state): State<AppState>,
) -> Result<Json<Value>, SyncError> {
    let store = store_from_state(&state);
    let data = store.list_outbound_all().await.map_err(SyncError::from)?;
    Ok(Json(json!({ "data": data })))
}

pub async fn retry(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, SyncError> {
    let mut store = store_from_state(&state);
    let rec = retry_outbound(&mut store, &id)
        .await
        .map_err(SyncError::from)?;
    Ok(Json(serde_json::to_value(rec).unwrap_or(json!({}))))
}

pub async fn history(
    _auth: AdminAuth,
    State(state): State<AppState>,
) -> Result<Json<Value>, SyncError> {
    let store = store_from_state(&state);
    let data = store.list_audit(50).await.map_err(SyncError::from)?;
    Ok(Json(json!({ "data": data })))
}

pub struct SyncError {
    message: String,
}

impl SyncError {
    fn msg(m: impl Into<String>) -> Self {
        Self { message: m.into() }
    }
}

impl From<anyhow::Error> for SyncError {
    fn from(value: anyhow::Error) -> Self {
        Self {
            message: value.to_string(),
        }
    }
}

impl axum::response::IntoResponse for SyncError {
    fn into_response(self) -> axum::response::Response {
        (
            axum::http::StatusCode::BAD_REQUEST,
            Json(cbt_common::error::ApiErrorBody::new(
                "sync_error",
                &self.message,
            )),
        )
            .into_response()
    }
}

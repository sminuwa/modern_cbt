use axum::{extract::State, http::StatusCode, Json};
use centre_auth::AdminAuth;
use centre_core::{AdminRuntimeOverview, PHASE_LABEL, SERVICE_NAME};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::ops::{attendance_camera_enabled, put_centre_setting_bool};
use crate::routes::health::check_database;
use crate::routes::ops::OpsError;
use crate::state::AppState;

pub async fn runtime_overview(
    _auth: AdminAuth,
    State(state): State<AppState>,
) -> Json<AdminRuntimeOverview> {
    let database = check_database(&state.pool).await;
    let status = if database.ok { "ok" } else { "degraded" };

    Json(AdminRuntimeOverview {
        service: SERVICE_NAME.into(),
        status: status.into(),
        instance_id: state.instance_id,
        phase: PHASE_LABEL.into(),
        version: state.version.into(),
        uptime_secs: state.started_at.elapsed().as_secs(),
        bind: state.bind.clone(),
        database,
        postgres_loopback_enforced: state.require_loopback_db,
        process_mode: state.process_mode.clone(),
        manager_note: "Closing Centre Manager must never stop this Runtime process.".into(),
    })
}

/// Gracefully stop Runtime, then re-launch the same binary (same args / cwd).
pub async fn runtime_restart(
    _auth: AdminAuth,
    State(state): State<AppState>,
) -> Json<Value> {
    tracing::warn!(
        instance_id = %state.instance_id,
        "admin requested Runtime restart"
    );
    state.shutdown.request_restart();
    Json(json!({
        "ok": true,
        "restarting": true,
        "message": "Runtime is restarting. Wait a few seconds, then refresh.",
    }))
}

#[derive(Debug, Deserialize)]
pub struct CentreSettingsBody {
    pub attendance_camera_enabled: Option<bool>,
}

pub async fn centre_settings_get(
    _auth: AdminAuth,
    State(state): State<AppState>,
) -> Result<Json<Value>, OpsError> {
    let enabled = attendance_camera_enabled(&state.pool)
        .await
        .map_err(OpsError::from)?;
    Ok(Json(json!({
        "data": {
            "attendance_camera_enabled": enabled,
        }
    })))
}

pub async fn centre_settings_put(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Json(body): Json<CentreSettingsBody>,
) -> Result<Json<Value>, OpsError> {
    let Some(enabled) = body.attendance_camera_enabled else {
        return Err(OpsError::msg(
            StatusCode::BAD_REQUEST,
            "settings_required",
            "attendance_camera_enabled is required.",
        ));
    };
    put_centre_setting_bool(&state.pool, "attendance_camera_enabled", enabled)
        .await
        .map_err(OpsError::from)?;
    Ok(Json(json!({
        "data": {
            "attendance_camera_enabled": enabled,
        }
    })))
}

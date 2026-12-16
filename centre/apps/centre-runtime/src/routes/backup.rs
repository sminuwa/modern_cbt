//! Admin backup / restore — operational state only (no exam papers).

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use centre_auth::AdminAuth;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::backup;
use crate::state::AppState;

pub struct BackupError {
    status: StatusCode,
    code: &'static str,
    message: String,
}

impl BackupError {
    fn conflict(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::CONFLICT,
            code: "backup_conflict",
            message: message.into(),
        }
    }

    fn bad(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            code: "backup_error",
            message: message.into(),
        }
    }

    fn not_found(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            code: "backup_not_found",
            message: message.into(),
        }
    }
}

impl From<anyhow::Error> for BackupError {
    fn from(value: anyhow::Error) -> Self {
        let message = value.to_string();
        if message.contains("still writing") {
            Self::conflict(message)
        } else if message.contains("not found") || message.contains("missing") {
            Self::not_found(message)
        } else {
            Self::bad(message)
        }
    }
}

impl axum::response::IntoResponse for BackupError {
    fn into_response(self) -> axum::response::Response {
        (
            self.status,
            Json(cbt_common::error::ApiErrorBody::new(
                self.code,
                &self.message,
            )),
        )
            .into_response()
    }
}

pub async fn status(
    _auth: AdminAuth,
    State(state): State<AppState>,
) -> Result<Json<Value>, BackupError> {
    Ok(Json(json!({
        "data": backup::status_summary(&state.centre_data_dir)
    })))
}

pub async fn list(
    _auth: AdminAuth,
    State(state): State<AppState>,
) -> Result<Json<Value>, BackupError> {
    let data = backup::list_backups(&state.centre_data_dir).map_err(BackupError::from)?;
    Ok(Json(json!({ "data": data })))
}

#[derive(Debug, Deserialize)]
pub struct CreateBody {
    pub notes: Option<String>,
}

pub async fn create(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Json(body): Json<CreateBody>,
) -> Result<Json<Value>, BackupError> {
    let manifest = backup::create_backup(
        &state.pool,
        &state.centre_data_dir,
        state.version,
        body.notes,
    )
    .await
    .map_err(BackupError::from)?;
    Ok(Json(json!({ "data": manifest })))
}

pub async fn delete(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, BackupError> {
    backup::delete_backup(&state.centre_data_dir, &id).map_err(BackupError::from)?;
    Ok(Json(json!({ "ok": true, "id": id })))
}

#[derive(Debug, Deserialize)]
pub struct RestoreBody {
    pub confirm: bool,
}

pub async fn restore(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<RestoreBody>,
) -> Result<Json<Value>, BackupError> {
    if !body.confirm {
        return Err(BackupError::bad(
            "Set confirm=true to restore. This overwrites local operational data.",
        ));
    }
    let data = backup::restore_backup(&state.pool, &state.centre_data_dir, &id)
        .await
        .map_err(BackupError::from)?;
    Ok(Json(json!({ "data": data })))
}

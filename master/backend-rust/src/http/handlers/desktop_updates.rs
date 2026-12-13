//! Public desktop update check (no auth) — Centre Manager / Candidate Client.

use laravel::prelude::*;
use serde_json::json;

use crate::support::api_error::json_error;
use crate::support::desktop_updates;

#[laravel::query]
pub struct UpdateQuery {
    pub current: Option<String>,
    pub target: Option<String>,
    pub arch: Option<String>,
}

pub async fn show(
    Params(app): Params<String>,
    Query(q): Query<UpdateQuery>,
) -> laravel::Result<Response> {
    let current = q.current.unwrap_or_else(|| "0.0.0".into());
    match desktop_updates::evaluate(app.trim(), &current) {
        Ok(data) => Ok(Json(json!({ "data": data })).into_response()),
        Err(message) => Ok(json_error(
            StatusCode::NOT_FOUND,
            "unknown_app",
            &message,
        )),
    }
}

/// Tauri updater static JSON (`latest.json` shape).
/// Path-style: `/desktop-updates/{app}/tauri/{target}/{arch}/{current}`
pub async fn tauri_path(
    Params((app, target, arch, current)): Params<(String, String, String, String)>,
) -> laravel::Result<Response> {
    tauri_response(&app, &current, Some(&target), Some(&arch))
}

/// Query-style: `/desktop-updates/{app}/tauri?current=&target=&arch=`
pub async fn tauri_query(
    Params(app): Params<String>,
    Query(q): Query<UpdateQuery>,
) -> laravel::Result<Response> {
    let current = q.current.unwrap_or_else(|| "0.0.0".into());
    tauri_response(
        &app,
        &current,
        q.target.as_deref(),
        q.arch.as_deref(),
    )
}

fn tauri_response(
    app: &str,
    current: &str,
    target: Option<&str>,
    arch: Option<&str>,
) -> laravel::Result<Response> {
    match desktop_updates::tauri_manifest(app.trim(), current, target, arch) {
        Ok(None) => Ok(StatusCode::NO_CONTENT.into_response()),
        Ok(Some(body)) => Ok(Json(body).into_response()),
        Err(message) if message.starts_with("Unknown") => Ok(json_error(
            StatusCode::NOT_FOUND,
            "unknown_app",
            &message,
        )),
        Err(message) => Ok(json_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "updater_not_configured",
            &message,
        )),
    }
}

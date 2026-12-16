//! Proxy desktop update checks to Master (public — workstations / Manager).

use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct UpdateQuery {
    pub current: Option<String>,
}

fn normalize_master_api(base: &str) -> String {
    let b = base.trim().trim_end_matches('/');
    if b.ends_with("/api/v1") {
        b.to_string()
    } else if b.ends_with("/api") {
        format!("{b}/v1")
    } else {
        format!("{b}/api/v1")
    }
}

fn urlencoding_encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[derive(Debug, Deserialize)]
pub struct TauriUpdateQuery {
    pub current: Option<String>,
    pub target: Option<String>,
    pub arch: Option<String>,
}

/// Tauri updater JSON (or 204). Proxies Master `/desktop-updates/{app}/tauri`.
pub async fn tauri_check(
    State(state): State<AppState>,
    Path(app): Path<String>,
    Query(q): Query<TauriUpdateQuery>,
) -> axum::response::Response {
    use axum::response::IntoResponse;

    let current = q.current.unwrap_or_else(|| "0.0.0".into());
    let creds = state.sync_credentials().await;
    let Some(master) = creds
        .master_base_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(normalize_master_api)
    else {
        return (
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({
                "error": { "code": "master_unlinked", "message": "Master is not linked." }
            })),
        )
            .into_response();
    };

    let mut url = format!(
        "{master}/desktop-updates/{app}/tauri?current={}",
        urlencoding_encode(&current)
    );
    if let Some(t) = q.target.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        url.push_str(&format!("&target={}", urlencoding_encode(t)));
    }
    if let Some(a) = q.arch.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        url.push_str(&format!("&arch={}", urlencoding_encode(a)));
    }

    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            return (
                axum::http::StatusCode::BAD_GATEWAY,
                Json(json!({ "error": { "code": "client_error", "message": e.to_string() } })),
            )
                .into_response();
        }
    };

    match client
        .get(&url)
        .header("Accept", "application/json")
        .send()
        .await
    {
        Ok(res) if res.status().as_u16() == 204 => {
            axum::http::StatusCode::NO_CONTENT.into_response()
        }
        Ok(res) if res.status().is_success() => match res.json::<Value>().await {
            Ok(body) => Json(body).into_response(),
            Err(e) => (
                axum::http::StatusCode::BAD_GATEWAY,
                Json(json!({ "error": { "code": "bad_payload", "message": e.to_string() } })),
            )
                .into_response(),
        },
        Ok(res) => (
            res.status(),
            Json(json!({
                "error": {
                    "code": "master_status",
                    "message": format!("Master returned {}", res.status())
                }
            })),
        )
            .into_response(),
        Err(e) => (
            axum::http::StatusCode::BAD_GATEWAY,
            Json(json!({
                "error": {
                    "code": "master_unreachable",
                    "message": format!("Could not reach Master: {e}")
                }
            })),
        )
            .into_response(),
    }
}

pub async fn check(
    State(state): State<AppState>,
    Path(app): Path<String>,
    Query(q): Query<UpdateQuery>,
) -> Json<Value> {
    let current = q.current.unwrap_or_else(|| "0.0.0".into());
    let creds = state.sync_credentials().await;
    let Some(master) = creds
        .master_base_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(normalize_master_api)
    else {
        return Json(json!({
            "data": {
                "app": app,
                "current_version": current,
                "update_available": false,
                "required": false,
                "reachable": false,
                "note": "Master is not linked — update check skipped.",
            }
        }));
    };

    let url = format!(
        "{master}/desktop-updates/{app}?current={}",
        urlencoding_encode(&current)
    );

    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            return Json(json!({
                "data": {
                    "app": app,
                    "current_version": current,
                    "update_available": false,
                    "required": false,
                    "reachable": false,
                    "note": format!("Update client error: {e}"),
                }
            }));
        }
    };

    match client
        .get(&url)
        .header("Accept", "application/json")
        .send()
        .await
    {
        Ok(res) if res.status().is_success() => match res.json::<Value>().await {
            Ok(body) => Json(body),
            Err(e) => Json(json!({
                "data": {
                    "app": app,
                    "current_version": current,
                    "update_available": false,
                    "required": false,
                    "reachable": false,
                    "note": format!("Invalid update payload: {e}"),
                }
            })),
        },
        Ok(res) => Json(json!({
            "data": {
                "app": app,
                "current_version": current,
                "update_available": false,
                "required": false,
                "reachable": false,
                "note": format!("Master update check returned {}", res.status()),
            }
        })),
        Err(e) => Json(json!({
            "data": {
                "app": app,
                "current_version": current,
                "update_available": false,
                "required": false,
                "reachable": false,
                "note": format!("Could not reach Master for updates: {e}"),
            }
        })),
    }
}

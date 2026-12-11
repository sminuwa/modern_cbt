//! M2M auth for Centre Runtime sync (CentreServer client_id + secret).

use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use laravel::hash;
use laravel::http::Request;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::models::CentreServer;
use crate::support::api_error::json_error;
use crate::support::centre_service;

pub struct AuthenticatedCentreServer {
    pub server: CentreServer,
}

pub async fn authenticate(request: &Request) -> laravel::Result<Result<AuthenticatedCentreServer, Response>> {
    let Some(header) = request.header("Authorization") else {
        return Ok(Err(json_error(
            StatusCode::UNAUTHORIZED,
            "missing_credentials",
            "Authorization Basic required.",
        )));
    };
    let Some(encoded) = header.strip_prefix("Basic ").or_else(|| header.strip_prefix("basic "))
    else {
        return Ok(Err(json_error(
            StatusCode::UNAUTHORIZED,
            "missing_credentials",
            "Authorization Basic required.",
        )));
    };
    let Ok(decoded) = B64.decode(encoded.trim()) else {
        return Ok(Err(json_error(
            StatusCode::UNAUTHORIZED,
            "invalid_credentials",
            "Invalid Basic auth encoding.",
        )));
    };
    let Ok(pair) = String::from_utf8(decoded) else {
        return Ok(Err(json_error(
            StatusCode::UNAUTHORIZED,
            "invalid_credentials",
            "Invalid Basic auth encoding.",
        )));
    };
    let Some((client_id, client_secret)) = pair.split_once(':') else {
        return Ok(Err(json_error(
            StatusCode::UNAUTHORIZED,
            "invalid_credentials",
            "Invalid Basic auth credentials.",
        )));
    };

    let Some(server) = CentreServer::query()
        .filter(CentreServer::client_id.eq(client_id.to_string()))
        .first()
        .await?
    else {
        return Ok(Err(json_error(
            StatusCode::UNAUTHORIZED,
            "invalid_credentials",
            "Unknown centre server client.",
        )));
    };

    if server.status != "active" {
        let (code, message) = match server.status.as_str() {
            "revoked" => (
                "server_revoked",
                "Centre server was revoked. Register a new server in Master and paste the new client ID and secret.",
            ),
            "pending" => (
                "server_inactive",
                "Centre server is pending activation in Master.",
            ),
            _ => (
                "server_inactive",
                "Centre server is not active in Master. Activate it (or register a new one) before linking.",
            ),
        };
        return Ok(Err(json_error(StatusCode::FORBIDDEN, code, message)));
    }

    if !hash::check(client_secret, &server.client_secret_hash).await {
        return Ok(Err(json_error(
            StatusCode::UNAUTHORIZED,
            "invalid_credentials",
            "Invalid centre server credentials.",
        )));
    }

    // Touch heartbeat / last_seen without requiring Sanctum user.
    let _ = centre_service::heartbeat(server.clone(), Some("syncing".into()), None, None).await?;

    Ok(Ok(AuthenticatedCentreServer { server }))
}

pub fn package_assigned_to_centre(assigned: &Option<laravel::db::Json<serde_json::Value>>, centre_id: Uuid) -> bool {
    let Some(json) = assigned else {
        // No assignment list → treat as available to all centres.
        return true;
    };
    let Some(arr) = json.as_array() else {
        return true;
    };
    if arr.is_empty() {
        return true;
    }
    arr.iter().any(|c| {
        c.get("id")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<Uuid>().ok())
            == Some(centre_id)
            || c.as_str().and_then(|s| s.parse::<Uuid>().ok()) == Some(centre_id)
    })
}

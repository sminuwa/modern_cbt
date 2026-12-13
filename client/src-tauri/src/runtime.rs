use reqwest::StatusCode;
use serde_json::{json, Value};
use std::time::Duration;

use crate::config::ClientConfig;

async fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| e.to_string())
}

fn base(cfg: &ClientConfig) -> String {
    cfg.runtime_base_url.trim_end_matches('/').to_string()
}

async fn read_error(res: reqwest::Response) -> String {
    let status = res.status();
    let body = res.text().await.unwrap_or_default();
    if let Ok(v) = serde_json::from_str::<Value>(&body) {
        if let Some(msg) = v
            .pointer("/error/message")
            .or_else(|| v.get("message"))
            .and_then(|m| m.as_str())
        {
            return format!("{msg} ({status})");
        }
    }
    if body.is_empty() {
        format!("HTTP {status}")
    } else {
        format!("{body} ({status})")
    }
}

pub async fn check_desktop_update(cfg: &ClientConfig) -> Result<Value, String> {
    let current = env!("CARGO_PKG_VERSION");
    let url = format!(
        "{}/v1/updates/candidate-client?current={}",
        base(cfg),
        urlencoding_simple(current)
    );
    let res = client()
        .await?
        .get(url)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| format!("Update check failed: {e}"))?;
    if !res.status().is_success() {
        return Err(read_error(res).await);
    }
    let body: Value = res.json().await.map_err(|e| e.to_string())?;
    Ok(body.get("data").cloned().unwrap_or(body))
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

pub async fn health(cfg: &ClientConfig) -> Result<String, String> {
    let url = format!("{}/v1/health", base(cfg));
    let res = client()
        .await?
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Runtime unreachable: {e}"))?;
    if !res.status().is_success() {
        return Err(read_error(res).await);
    }
    res.text().await.map_err(|e| e.to_string())
}

/// Fast reachability check used to freeze the exam UI when Runtime drops offline.
pub async fn ping(cfg: &ClientConfig) -> Result<(), String> {
    let url = format!("{}/v1/health", base(cfg));
    let quick = reqwest::Client::builder()
        .timeout(Duration::from_secs(3))
        .build()
        .map_err(|e| e.to_string())?;
    let res = quick
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Runtime unreachable: {e}"))?;
    if !res.status().is_success() {
        return Err(read_error(res).await);
    }
    Ok(())
}

pub async fn register_workstation(cfg: &ClientConfig) -> Result<Value, String> {
    let url = format!("{}/v1/workstations/register", base(cfg));
    let body = json!({
        // Candidate Client uses open LAN join (empty token). Optional provisioned token still works.
        "join_token": cfg.join_token,
        "device_id": cfg.device_id,
        "display_name": cfg.display_name,
        "client_version": env!("CARGO_PKG_VERSION"),
    });
    let res = client()
        .await?
        .post(url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Register failed: {e}"))?;
    if !res.status().is_success() {
        return Err(read_error(res).await);
    }
    res.json().await.map_err(|e| e.to_string())
}

pub async fn heartbeat(cfg: &ClientConfig) -> Result<Value, String> {
    let url = format!("{}/v1/workstations/heartbeat", base(cfg));
    let body = json!({
        "join_token": cfg.join_token,
        "device_id": cfg.device_id,
        "client_version": env!("CARGO_PKG_VERSION"),
        "health": { "phase": "14", "fullscreen": true },
    });
    let res = client()
        .await?
        .post(url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Heartbeat failed: {e}"))?;
    if res.status() == StatusCode::UNAUTHORIZED {
        return Err(read_error(res).await);
    }
    if !res.status().is_success() {
        return Err(read_error(res).await);
    }
    res.json().await.map_err(|e| e.to_string())
}

pub async fn login(
    cfg: &ClientConfig,
    candidate_number: &str,
    password: &str,
) -> Result<Value, String> {
    let url = format!("{}/v1/candidate/login", base(cfg));
    let body = json!({
        "candidate_number": candidate_number,
        "password": password,
        "device_id": cfg.device_id,
        "display_name": cfg.display_name,
        "client_version": env!("CARGO_PKG_VERSION"),
    });
    let res = client()
        .await?
        .post(url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Login failed: {e}"))?;
    if !res.status().is_success() {
        return Err(read_error(res).await);
    }
    res.json().await.map_err(|e| e.to_string())
}

pub async fn start_exam(
    cfg: &ClientConfig,
    package_id: &str,
    candidate_number: &str,
) -> Result<Value, String> {
    let url = format!("{}/v1/candidate/exams/{package_id}/start", base(cfg));
    let body = json!({
        "candidate_number": candidate_number,
        "device_id": cfg.device_id,
    });
    let res = client()
        .await?
        .post(url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Start exam failed: {e}"))?;
    if !res.status().is_success() {
        return Err(read_error(res).await);
    }
    res.json().await.map_err(|e| e.to_string())
}

pub async fn save_answers(
    cfg: &ClientConfig,
    package_id: &str,
    candidate_number: &str,
    client_event_id: &str,
    answers: Value,
    marked_for_review: Value,
) -> Result<Value, String> {
    let url = format!("{}/v1/candidate/exams/{package_id}/answers", base(cfg));
    let body = json!({
        "candidate_number": candidate_number,
        "client_event_id": client_event_id,
        "answers": answers,
        "marked_for_review": marked_for_review,
    });
    let res = client()
        .await?
        .post(url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Save answers failed: {e}"))?;
    if !res.status().is_success() {
        return Err(read_error(res).await);
    }
    res.json().await.map_err(|e| e.to_string())
}

pub async fn submit_exam(
    cfg: &ClientConfig,
    package_id: &str,
    candidate_number: &str,
    client_event_id: &str,
    answers: Value,
    marked_for_review: Value,
) -> Result<Value, String> {
    let url = format!("{}/v1/candidate/exams/{package_id}/submit", base(cfg));
    let body = json!({
        "candidate_number": candidate_number,
        "client_event_id": client_event_id,
        "answers": answers,
        "marked_for_review": marked_for_review,
        "device_id": cfg.device_id,
    });
    let res = client()
        .await?
        .post(url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Submit failed: {e}"))?;
    if !res.status().is_success() {
        return Err(read_error(res).await);
    }
    res.json().await.map_err(|e| e.to_string())
}

pub async fn logout(cfg: &ClientConfig) -> Result<Value, String> {
    let url = format!("{}/v1/candidate/logout", base(cfg));
    let body = json!({ "device_id": cfg.device_id });
    let res = client()
        .await?
        .post(url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Logout failed: {e}"))?;
    if !res.status().is_success() {
        return Err(read_error(res).await);
    }
    res.json().await.map_err(|e| e.to_string())
}

/// Phase 15-lite: webcam attendance check-in (optional start-of-exam still).
pub async fn record_attendance(
    cfg: &ClientConfig,
    package_id: &str,
    candidate_number: &str,
    candidate_name: Option<&str>,
    camera_status: &str,
    photo_base64: Option<&str>,
    photo_content_type: Option<&str>,
) -> Result<Value, String> {
    let url = format!("{}/v1/candidate/exams/{package_id}/attendance", base(cfg));
    let mut body = json!({
        "candidate_number": candidate_number,
        "camera_status": camera_status,
    });
    if let Some(name) = candidate_name.map(str::trim).filter(|s| !s.is_empty()) {
        body["candidate_name"] = json!(name);
    }
    if let Some(photo) = photo_base64.map(str::trim).filter(|s| !s.is_empty()) {
        body["photo_base64"] = json!(photo);
    }
    if let Some(ctype) = photo_content_type.map(str::trim).filter(|s| !s.is_empty()) {
        body["photo_content_type"] = json!(ctype);
    }
    let res = client()
        .await?
        .post(url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Attendance failed: {e}"))?;
    if !res.status().is_success() {
        return Err(read_error(res).await);
    }
    res.json().await.map_err(|e| e.to_string())
}

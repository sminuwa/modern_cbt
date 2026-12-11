use laravel::db::Json;
use laravel::http::Request;
use laravel::model::create;
use serde_json::Value;

use crate::models::{AuditLog, User};

pub async fn record(
    action: &str,
    actor: Option<&User>,
    college_id: Option<laravel::str::Uuid>,
    subject_type: Option<&str>,
    subject_id: Option<String>,
    meta: Option<Value>,
    request: Option<&Request>,
) -> laravel::Result<AuditLog> {
    let (ip, ua) = match request {
        Some(req) => (
            Some(req.ip().to_string()),
            req.header("user-agent").map(|s| s.to_string()),
        ),
        None => (None, None),
    };

    create!(AuditLog {
        id: laravel::str::uuid7(),
        actor_user_id: actor.map(|u| u.id),
        college_id,
        action: action.to_string(),
        subject_type: subject_type.map(|s| s.to_string()),
        subject_id,
        meta: meta.map(Json),
        ip_address: ip,
        user_agent: ua,
    })
    .await
}

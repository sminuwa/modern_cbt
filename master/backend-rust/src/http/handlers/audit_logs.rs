use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

use crate::models::{AuditLog, User};
use crate::support::api_pagination;
use crate::support::rbac;
use crate::support::tenant::college_header_matches;

#[laravel::query]
pub struct AuditListQuery {
    pub per_page: Option<u32>,
    pub page: Option<u32>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<AuditListQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
        return Ok(response);
    }

    let logs = AuditLog::query()
        .filter(AuditLog::college_id.eq(college_id) | AuditLog::college_id.is_null())
        .order_by(AuditLog::created_at.desc())
        .get()
        .await?;

    let data: Vec<_> = logs
        .into_iter()
        .map(|log| {
            json!({
                "id": log.id,
                "actor_user_id": log.actor_user_id,
                "college_id": log.college_id,
                "action": log.action,
                "subject_type": log.subject_type,
                "subject_id": log.subject_id,
                "meta": log.meta,
                "ip_address": log.ip_address,
                "created_at": log.created_at,
            })
        })
        .collect();

    let per_page = api_pagination::per_page(filters.per_page, 50, 100);
    let page = api_pagination::page(filters.page);
    let (page_data, meta) = api_pagination::paginate_vec(data, page, per_page);
    Ok(Json(api_pagination::envelope(json!(page_data), meta)).into_response())
}

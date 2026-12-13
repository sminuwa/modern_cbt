//! Master Live Monitoring — college-scoped near-live aggregates.

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

use crate::models::User;
use crate::support::monitoring_service;
use crate::support::rbac;
use crate::support::tenant::college_header_matches;

#[laravel::query]
pub struct MonitoringQuery {
    pub examination_id: Option<Uuid>,
    pub centre_id: Option<Uuid>,
    pub entity_type: Option<String>,
    pub limit: Option<u32>,
}

pub async fn overview(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<MonitoringQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "results.view").await? {
        return Ok(response);
    }

    let data = monitoring_service::overview(college_id, filters.examination_id).await?;
    Ok(Json(json!({ "data": data })).into_response())
}

pub async fn centres(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<MonitoringQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "results.view").await? {
        return Ok(response);
    }

    let payload = monitoring_service::centres(college_id, filters.examination_id).await?;
    Ok(Json(payload).into_response())
}

pub async fn activity(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<MonitoringQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "results.view").await? {
        return Ok(response);
    }

    let limit = filters.limit.unwrap_or(50).clamp(1, 200) as usize;
    let payload = monitoring_service::activity(
        college_id,
        filters.examination_id,
        filters.entity_type.as_deref(),
        filters.centre_id,
        limit,
    )
    .await?;
    Ok(Json(payload).into_response())
}

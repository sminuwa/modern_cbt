//! Phase 18 — college-scoped examination results (list / approve / publish).

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::model::update;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use serde_json::json;
use std::collections::HashMap;

use crate::models::{Examination, ExaminationResult, User};
use crate::support::api_error::json_error;
use crate::support::api_pagination;
use crate::support::rbac;
use crate::support::results_service;
use crate::support::tenant::college_header_matches;

#[laravel::query]
pub struct ResultsListQuery {
    pub examination_id: Option<Uuid>,
    pub status: Option<String>,
    pub q: Option<String>,
    pub per_page: Option<u32>,
    pub page: Option<u32>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<ResultsListQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "results.view").await? {
        return Ok(response);
    }

    let mut query = ExaminationResult::query()
        .filter(ExaminationResult::college_id.eq(college_id))
        .order_by(ExaminationResult::scored_at.desc());
    if let Some(examination_id) = filters.examination_id {
        query = query.filter(ExaminationResult::examination_id.eq(examination_id));
    }
    if let Some(status) = filters.status.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        query = query.filter(ExaminationResult::status.eq(status.to_string()));
    }

    let mut rows = query.get().await?;
    // One row per exam+candidate (older package versions used to create duplicates).
    rows = results_service::dedupe_canonical(rows);
    if let Some(q) = filters.q.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let needle = q.to_ascii_lowercase();
        rows.retain(|row| {
            format!(
                "{} {}",
                row.candidate_number,
                row.candidate_name.as_deref().unwrap_or("")
            )
            .to_ascii_lowercase()
            .contains(&needle)
        });
    }

    let exam_ids: Vec<Uuid> = rows
        .iter()
        .map(|r| r.examination_id)
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    let mut titles: HashMap<Uuid, String> = HashMap::new();
    if !exam_ids.is_empty() {
        let exams = Examination::query()
            .filter(Examination::college_id.eq(college_id))
            .filter(Examination::id.is_in(exam_ids))
            .get()
            .await?;
        for exam in exams {
            titles.insert(exam.id, exam.title);
        }
    }

    let data: Vec<_> = rows
        .iter()
        .map(|row| {
            results_service::summary(row, titles.get(&row.examination_id).map(String::as_str))
        })
        .collect();
    let per_page = api_pagination::per_page(filters.per_page, 15, 100);
    let page = api_pagination::page(filters.page);
    let (page_data, meta) = api_pagination::paginate_vec(data, page, per_page);
    Ok(Json(api_pagination::envelope(json!(page_data), meta)).into_response())
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params((college_id, result_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "results.view").await? {
        return Ok(response);
    }

    let Some(row) = ExaminationResult::query()
        .filter(ExaminationResult::id.eq(result_id))
        .filter(ExaminationResult::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Result not found.",
        ));
    };
    let title = Examination::query()
        .filter(Examination::id.eq(row.examination_id))
        .first()
        .await?
        .map(|e| e.title);
    Ok(Json(json!({
        "data": results_service::detail(&row, title.as_deref())
    }))
    .into_response())
}

pub async fn approve(
    Authenticated(user): Authenticated<User>,
    Params((college_id, result_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "results.approve").await? {
        return Ok(response);
    }

    let Some(mut row) = ExaminationResult::query()
        .filter(ExaminationResult::id.eq(result_id))
        .filter(ExaminationResult::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Result not found.",
        ));
    };
    if row.status != "provisional" {
        return Ok(json_error(
            StatusCode::CONFLICT,
            "conflict",
            "Only provisional results can be approved.",
        ));
    }
    update!(row {
        status: "approved".to_string(),
        approved_at: Some(laravel::now()),
        approved_by: Some(user.id),
    })
    .await?;

    let title = Examination::query()
        .filter(Examination::id.eq(row.examination_id))
        .first()
        .await?
        .map(|e| e.title);
    Ok(Json(json!({
        "data": results_service::summary(&row, title.as_deref())
    }))
    .into_response())
}

pub async fn publish(
    Authenticated(user): Authenticated<User>,
    Params((college_id, result_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "results.approve").await? {
        return Ok(response);
    }

    let Some(mut row) = ExaminationResult::query()
        .filter(ExaminationResult::id.eq(result_id))
        .filter(ExaminationResult::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Result not found.",
        ));
    };
    if row.status != "approved" {
        return Ok(json_error(
            StatusCode::CONFLICT,
            "conflict",
            "Only approved results can be published.",
        ));
    }
    update!(row {
        status: "published".to_string(),
        published_at: Some(laravel::now()),
        published_by: Some(user.id),
    })
    .await?;

    let title = Examination::query()
        .filter(Examination::id.eq(row.examination_id))
        .first()
        .await?
        .map(|e| e.title);
    Ok(Json(json!({
        "data": results_service::summary(&row, title.as_deref())
    }))
    .into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct ScoreInboundBody {
    pub limit: Option<u32>,
}

pub async fn score_inbound(
    Authenticated(user): Authenticated<User>,
    Params((college_id, exam_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<ScoreInboundBody>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "results.approve").await? {
        return Ok(response);
    }

    let Some(exam) = Examination::query()
        .filter(Examination::id.eq(exam_id))
        .filter(Examination::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Examination not found.",
        ));
    };

    let limit = form.limit.unwrap_or(100) as usize;
    let data = results_service::reprocess_exam_inbound(college_id, &exam, limit).await?;
    Ok(Json(json!({ "data": data })).into_response())
}

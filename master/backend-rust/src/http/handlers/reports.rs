//! Phase 19 — college-scoped reports / analytics / CSV export.

use laravel::auth::Authenticated;
use laravel::http::{Download, Request};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;
use std::collections::HashMap;

use crate::models::{Examination, User};
use crate::support::api_error::json_error;
use crate::support::csv_util;
use crate::support::rbac;
use crate::support::reports_service::{self, DEFAULT_PASS_PERCENT};
use crate::support::tenant::college_header_matches;

#[laravel::query]
pub struct ReportsQuery {
    pub examination_id: Option<Uuid>,
    pub status: Option<String>,
    pub group_by: Option<String>,
    pub pass_threshold: Option<f64>,
}

fn threshold(q: &ReportsQuery) -> f64 {
    q.pass_threshold
        .filter(|v| *v >= 0.0 && *v <= 100.0)
        .unwrap_or(DEFAULT_PASS_PERCENT)
}

pub async fn summary(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<ReportsQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "results.view").await? {
        return Ok(response);
    }

    let group_by = filters
        .group_by
        .as_deref()
        .unwrap_or("exam")
        .trim()
        .to_ascii_lowercase();
    let status = filters.status.as_deref();
    let data = reports_service::summary(
        college_id,
        filters.examination_id,
        status,
        &group_by,
        threshold(&filters),
    )
    .await?;
    Ok(Json(json!({ "data": data })).into_response())
}

pub async fn export_results(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<ReportsQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "results.view").await? {
        return Ok(response);
    }

    let rows = reports_service::load_results(
        college_id,
        filters.examination_id,
        filters.status.as_deref(),
    )
    .await?;
    if rows.len() > 20_000 {
        return Ok(json_error(
            StatusCode::BAD_REQUEST,
            "export_too_large",
            "Refine filters — export is capped at 20,000 rows.",
        ));
    }

    let exam_ids: Vec<Uuid> = rows
        .iter()
        .map(|r| r.examination_id)
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    let mut titles: HashMap<Uuid, String> = HashMap::new();
    if !exam_ids.is_empty() {
        for exam in Examination::query()
            .filter(Examination::college_id.eq(college_id))
            .filter(Examination::id.is_in(exam_ids))
            .get()
            .await?
        {
            titles.insert(exam.id, exam.title);
        }
    }

    let thresh = threshold(&filters);
    let header: Vec<String> = reports_service::results_csv_headers()
        .into_iter()
        .map(str::to_string)
        .collect();
    let mut lines = vec![csv_util::join_row(&header)];
    for row in &rows {
        let cells = reports_service::result_csv_row(
            row,
            titles.get(&row.examination_id).map(String::as_str),
            thresh,
        );
        lines.push(csv_util::join_row(&cells));
    }
    let csv = format!("{}\n", lines.join("\n"));
    Ok(Download::new(format!("results-{college_id}.csv"), csv).into_response())
}

/// Lightweight attendance rollup from scored results that include a centre_id
/// (full biometric attendance analytics remain deferred).
pub async fn attendance(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<ReportsQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "results.view").await? {
        return Ok(response);
    }

    let rows = reports_service::load_results(
        college_id,
        filters.examination_id,
        filters.status.as_deref(),
    )
    .await?;
    let with_centre = rows.iter().filter(|r| r.centre_id.is_some()).count();
    let without_centre = rows.len().saturating_sub(with_centre);
    Ok(Json(json!({
        "data": {
            "scored_attempts": rows.len(),
            "with_centre": with_centre,
            "without_centre": without_centre,
            "note": "Centre-linked scored attempts. Hall attendance check-ins live on Centre Runtime reports.",
        }
    }))
    .into_response())
}

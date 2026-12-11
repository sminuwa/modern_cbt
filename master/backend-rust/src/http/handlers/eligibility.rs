use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

use crate::models::{Candidate, Registration, User};
use crate::support::api_error::json_error;
use crate::support::rbac;
use crate::support::tenant::college_header_matches;

#[laravel::query]
pub struct EligibilityQuery {
    pub mode: Option<String>,
    pub course_id: Option<Uuid>,
    pub session_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub level_id: Option<Uuid>,
    pub label: Option<String>,
    pub examination_id: Option<Uuid>,
}

/// Candidates eligible to sit — active people with registered rows matching scope.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<EligibilityQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
        return Ok(response);
    }

    let mode = filters
        .mode
        .clone()
        .unwrap_or_else(|| "course".to_string())
        .to_lowercase();

    if mode == "course" && (filters.course_id.is_none() || filters.session_id.is_none()) {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "Course eligibility requires course_id and session_id.",
        ));
    }
    if mode == "event" && filters.label.as_ref().map(|s| s.trim().is_empty()).unwrap_or(true) {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "Event eligibility requires a label.",
        ));
    }
    if mode == "open"
        && filters.examination_id.is_none()
        && filters.label.as_ref().map(|s| s.trim().is_empty()).unwrap_or(true)
    {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "Open eligibility requires examination_id or label.",
        ));
    }

    let mut query = Registration::query()
        .filter(Registration::college_id.eq(college_id))
        .filter(Registration::mode.eq(mode.clone()))
        .filter(Registration::status.eq("registered".to_string()))
        .with(Registration::candidate);

    if mode == "course" {
        query = query
            .filter(Registration::course_id.eq(filters.course_id))
            .filter(Registration::session_id.eq(filters.session_id));
        if filters.semester_id.is_some() {
            query = query.filter(Registration::semester_id.eq(filters.semester_id));
        }
    } else if mode == "event" {
        query = query.filter(Registration::label.eq(filters.label.clone()));
    } else {
        if filters.examination_id.is_some() {
            query = query.filter(Registration::examination_id.eq(filters.examination_id));
        }
        if filters.label.is_some() {
            query = query.filter(Registration::label.eq(filters.label.clone()));
        }
    }

    let rows = query.get().await?;
    let mut data = Vec::new();

    for registration in rows {
        let candidate: &Candidate = &registration.candidate;
        if candidate.status != "active" {
            continue;
        }
        if let Some(level_id) = filters.level_id {
            if candidate.level_id != Some(level_id) {
                continue;
            }
        }

        let name = match &candidate.other_names {
            Some(other) if !other.is_empty() => {
                format!("{} {} {}", candidate.first_name, other, candidate.last_name)
            }
            _ => format!("{} {}", candidate.first_name, candidate.last_name),
        };

        data.push(json!({
            "registration_id": registration.id,
            "candidate_id": candidate.id,
            "candidate_number": candidate.candidate_number,
            "name": name,
            "email": candidate.email,
            "candidate_type": candidate.candidate_type,
            "status": candidate.status,
            "mode": registration.mode,
            "label": registration.label,
            "course_id": registration.course_id,
            "session_id": registration.session_id,
            "semester_id": registration.semester_id,
            "examination_id": registration.examination_id,
        }));
    }

    let count = data.len();
    Ok(Json(json!({
        "data": data,
        "meta": {
            "count": count,
            "mode": mode,
            "filters": {
                "course_id": filters.course_id,
                "session_id": filters.session_id,
                "semester_id": filters.semester_id,
                "level_id": filters.level_id,
                "label": filters.label,
                "examination_id": filters.examination_id,
            }
        }
    }))
    .into_response())
}

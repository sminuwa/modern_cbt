use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::model::update;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::models::{Candidate, Course, Registration, User};
use crate::support::api_error::json_error;
use crate::support::api_pagination;
use crate::support::rbac;
use crate::support::tenant::college_header_matches;

#[laravel::query]
pub struct RegistrationListQuery {
    pub q: Option<String>,
    pub mode: Option<String>,
    pub status: Option<String>,
    pub course_id: Option<Uuid>,
    pub session_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub examination_id: Option<Uuid>,
    pub eligible: Option<String>,
    pub per_page: Option<u32>,
    pub page: Option<u32>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<RegistrationListQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
        return Ok(response);
    }

    let mut query = Registration::query()
        .filter(Registration::college_id.eq(college_id))
        .with((
            Registration::candidate,
            Registration::course,
            Registration::session,
            Registration::semester,
            Registration::examination,
        ))
        .order_by(Registration::created_at.desc());
    if let Some(mode) = &filters.mode {
        query = query.filter(Registration::mode.eq(mode.clone()));
    }
    if let Some(status) = &filters.status {
        query = query.filter(Registration::status.eq(status.clone()));
    } else if filters.eligible.as_deref() == Some("1") {
        query = query.filter(Registration::status.eq("registered".to_string()));
    }
    if let Some(course_id) = filters.course_id {
        query = query.filter(Registration::course_id.eq(course_id));
    }
    if let Some(session_id) = filters.session_id {
        query = query.filter(Registration::session_id.eq(session_id));
    }
    if let Some(semester_id) = filters.semester_id {
        query = query.filter(Registration::semester_id.eq(semester_id));
    }
    if let Some(examination_id) = filters.examination_id {
        query = query.filter(Registration::examination_id.eq(examination_id));
    }
    let mut registrations = query.get().await?;
    if let Some(q) = filters.q.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let needle = q.to_ascii_lowercase();
        registrations.retain(|row| {
            let c = &*row.candidate;
            format!(
                "{} {} {} {} {}",
                c.candidate_number,
                c.first_name,
                c.last_name,
                c.email.as_deref().unwrap_or(""),
                c.candidate_type
            )
            .to_ascii_lowercase()
            .contains(&needle)
        });
    }
    let data: Vec<_> = registrations
        .iter()
        .map(crate::support::registration_presenter::summary)
        .collect();
    let per_page = api_pagination::per_page(filters.per_page, 15, 100);
    let page = api_pagination::page(filters.page);
    let (page_data, meta) = api_pagination::paginate_vec(data, page, per_page);
    Ok(Json(api_pagination::envelope(json!(page_data), meta)).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreRegistration {
    #[validate(required)]
    pub candidate_id: Uuid,
    pub mode: Option<String>,
    pub label: Option<String>,
    pub examination_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub session_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub status: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<StoreRegistration>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "candidates.manage").await? {
        return Ok(response);
    }

    let mode = form
        .mode
        .clone()
        .unwrap_or_else(|| "course".to_string())
        .to_lowercase();
    if !matches!(mode.as_str(), "course" | "event" | "open") {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "mode must be course, event, or open.",
        ));
    }

    let Some(candidate) = Candidate::query()
        .filter(Candidate::id.eq(form.candidate_id))
        .filter(Candidate::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Candidate not found.",
        ));
    };

    if mode == "course" {
        if form.course_id.is_none() || form.session_id.is_none() {
            return Ok(json_error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation_failed",
                "Course mode requires course_id and session_id.",
            ));
        }
        let course_id = form.course_id.unwrap();
        let Some(_) = Course::query()
            .filter(Course::id.eq(course_id))
            .filter(Course::college_id.eq(college_id))
            .first()
            .await?
        else {
            return Ok(json_error(
                StatusCode::NOT_FOUND,
                "not_found",
                "Course not found.",
            ));
        };
    } else if mode == "event" {
        if form.label.as_ref().map(|s| s.trim().is_empty()).unwrap_or(true) {
            return Ok(json_error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation_failed",
                "Event mode requires a registration label.",
            ));
        }
    } else if form.examination_id.is_none() {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "Examination mode requires examination_id.",
        ));
    }

    let registration = laravel::model::create!(Registration {
        id: laravel::str::uuid7(),
        college_id,
        candidate_id: candidate.id,
        mode: mode.clone(),
        label: form.label.clone(),
        examination_id: form.examination_id,
        course_id: form.course_id,
        session_id: form.session_id,
        semester_id: form.semester_id,
        status: form
            .status
            .clone()
            .unwrap_or_else(|| "registered".to_string()),
        registered_at: Some(laravel::now()),
        meta: None::<laravel::db::Json<serde_json::Value>>,
    })
    .await?;

    Ok((StatusCode::CREATED, Json(json!({ "data": registration }))).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct BulkRegistration {
    pub mode: Option<String>,
    pub label: Option<String>,
    pub examination_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub session_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    /// Existing people by id (checkbox / picker flow).
    pub candidate_ids: Option<Vec<Uuid>>,
    /// Existing people by registration / candidate number (import flow).
    pub candidate_numbers: Option<Vec<String>>,
}

pub async fn bulk(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<BulkRegistration>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "candidates.manage").await? {
        return Ok(response);
    }

    let mode = form
        .mode
        .clone()
        .unwrap_or_else(|| "course".to_string())
        .to_lowercase();
    if !matches!(mode.as_str(), "course" | "event" | "open") {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "mode must be course, event, or open.",
        ));
    }

    if mode == "course" && (form.course_id.is_none() || form.session_id.is_none()) {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "Course mode requires course_id and session_id.",
        ));
    }
    if mode == "event" && form.label.as_ref().map(|s| s.trim().is_empty()).unwrap_or(true) {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "Event mode requires a registration label.",
        ));
    }
    if mode == "open" && form.examination_id.is_none() {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "Examination mode requires examination_id.",
        ));
    }

    let mut resolved: Vec<(Uuid, Option<String>)> = Vec::new();
    let mut seen_ids = std::collections::HashSet::new();
    let mut missing_numbers: Vec<String> = Vec::new();

    for candidate_id in form.candidate_ids.clone().unwrap_or_default() {
        if !seen_ids.insert(candidate_id) {
            continue;
        }
        resolved.push((candidate_id, None));
    }

    let mut seen_numbers = std::collections::HashSet::new();
    for raw in form.candidate_numbers.clone().unwrap_or_default() {
        let number = raw.trim().to_string();
        if number.is_empty() {
            continue;
        }
        let key = number.to_ascii_lowercase();
        if !seen_numbers.insert(key) {
            continue;
        }

        let Some(candidate) = Candidate::query()
            .filter(Candidate::college_id.eq(college_id))
            .filter(Candidate::candidate_number.eq(number.clone()))
            .first()
            .await?
        else {
            missing_numbers.push(number);
            continue;
        };

        if !seen_ids.insert(candidate.id) {
            continue;
        }
        resolved.push((candidate.id, Some(number)));
    }

    if resolved.is_empty() && missing_numbers.is_empty() {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "Provide candidate_ids or candidate_numbers.",
        ));
    }

    let requested = (resolved.len() + missing_numbers.len()) as u32;
    let mut created = 0u32;
    let mut skipped = 0u32;
    let mut missing = missing_numbers.len() as u32;

    for (candidate_id, _) in &resolved {
        let Some(candidate) = Candidate::query()
            .filter(Candidate::id.eq(*candidate_id))
            .filter(Candidate::college_id.eq(college_id))
            .first()
            .await?
        else {
            missing += 1;
            continue;
        };

        let mut existing = Registration::query()
            .filter(Registration::college_id.eq(college_id))
            .filter(Registration::candidate_id.eq(candidate.id))
            .filter(Registration::mode.eq(mode.clone()));

        if mode == "course" {
            existing = existing
                .filter(Registration::course_id.eq(form.course_id))
                .filter(Registration::session_id.eq(form.session_id))
                .filter(Registration::semester_id.eq(form.semester_id));
        } else if mode == "event" {
            existing = existing.filter(Registration::label.eq(form.label.clone()));
        } else {
            existing = existing
                .filter(Registration::examination_id.eq(form.examination_id))
                .filter(Registration::label.eq(form.label.clone()));
        }

        if existing.first().await?.is_some() {
            skipped += 1;
            continue;
        }

        laravel::model::create!(Registration {
            id: laravel::str::uuid7(),
            college_id,
            candidate_id: candidate.id,
            mode: mode.clone(),
            label: form.label.clone(),
            examination_id: form.examination_id,
            course_id: form.course_id,
            session_id: form.session_id,
            semester_id: form.semester_id,
            status: "registered".to_string(),
            registered_at: Some(laravel::now()),
            meta: None::<laravel::db::Json<serde_json::Value>>,
        })
        .await?;
        created += 1;
    }

    Ok(Json(json!({
        "data": {
            "created": created,
            "skipped": skipped,
            "missing": missing,
            "missing_numbers": missing_numbers,
            "requested": requested,
        }
    }))
    .into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateRegistration {
    #[validate(required, max_length(32))]
    pub status: String,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((college_id, registration_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<UpdateRegistration>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "candidates.manage").await? {
        return Ok(response);
    }

    let status = form.status.trim().to_ascii_lowercase();
    if !matches!(
        status.as_str(),
        "registered" | "withdrawn" | "deferred" | "cancelled" | "completed"
    ) {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "status must be registered, withdrawn, deferred, cancelled, or completed.",
        ));
    }

    let Some(mut registration) = Registration::query()
        .filter(Registration::id.eq(registration_id))
        .filter(Registration::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Registration not found.",
        ));
    };

    update!(registration { status: status.clone() }).await?;

    let Some(loaded) = Registration::query()
        .filter(Registration::id.eq(registration_id))
        .with((
            Registration::candidate,
            Registration::course,
            Registration::session,
            Registration::semester,
            Registration::examination,
        ))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "server_error",
            "Updated registration could not be reloaded.",
        ));
    };

    Ok(Json(json!({ "data": crate::support::registration_presenter::summary(&loaded) }))
        .into_response())
}

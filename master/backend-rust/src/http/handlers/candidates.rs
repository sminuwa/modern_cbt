use laravel::auth::Authenticated;
use laravel::http::{Download, Request, UploadedFile};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::models::{
    AcademicLevel, AcademicSession, Candidate, Department, Programme, Registration, User,
};
use crate::support::api_error::json_error;
use crate::support::api_pagination;
use crate::support::csv_util;
use crate::support::rbac;
use crate::support::tenant::college_header_matches;

fn normalize_status(status: &Option<String>, fallback: &str) -> String {
    match status.as_deref().unwrap_or(fallback) {
        "inactive" => "inactive".to_string(),
        "suspended" => "suspended".to_string(),
        "graduated" => "graduated".to_string(),
        "withdrawn" => "withdrawn".to_string(),
        _ => "active".to_string(),
    }
}

#[laravel::query]
pub struct CandidateListQuery {
    pub q: Option<String>,
    pub status: Option<String>,
    pub programme_id: Option<Uuid>,
    pub department_id: Option<Uuid>,
    pub level_id: Option<Uuid>,
    pub candidate_type: Option<String>,
    pub per_page: Option<u32>,
    pub page: Option<u32>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<CandidateListQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
        return Ok(response);
    }

    let mut query = Candidate::query()
        .filter(Candidate::college_id.eq(college_id))
        .with((
            Candidate::department,
            Candidate::programme,
            Candidate::level,
        ))
        .order_by(Candidate::candidate_number);

    if let Some(status) = &filters.status {
        query = query.filter(Candidate::status.eq(status.clone()));
    }
    if let Some(programme_id) = filters.programme_id {
        query = query.filter(Candidate::programme_id.eq(programme_id));
    }
    if let Some(department_id) = filters.department_id {
        query = query.filter(Candidate::department_id.eq(department_id));
    }
    if let Some(level_id) = filters.level_id {
        query = query.filter(Candidate::level_id.eq(level_id));
    }
    if let Some(candidate_type) = &filters.candidate_type {
        query = query.filter(Candidate::candidate_type.eq(candidate_type.clone()));
    }
    if let Some(q) = filters.q.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let pattern = format!("%{q}%");
        query = query.filter(
            Candidate::candidate_number.like(pattern.clone())
                | Candidate::first_name.like(pattern.clone())
                | Candidate::last_name.like(pattern.clone())
                | Candidate::email.like(pattern.clone())
                | Candidate::phone.like(pattern.clone())
                | Candidate::candidate_type.like(pattern.clone())
                | Candidate::status.like(pattern),
        );
    }

    let candidates = query.get().await?;
    let per_page = api_pagination::per_page(filters.per_page, 25, 100);
    let page = api_pagination::page(filters.page);
    let (page_data, meta) = api_pagination::paginate_vec(candidates, page, per_page);
    Ok(Json(api_pagination::envelope(json!(page_data), meta)).into_response())
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params((college_id, candidate_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
        return Ok(response);
    }

    let Some(candidate) = Candidate::query()
        .filter(Candidate::id.eq(candidate_id))
        .filter(Candidate::college_id.eq(college_id))
        .with((
            Candidate::department,
            Candidate::programme,
            Candidate::level,
        ))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Candidate not found.",
        ));
    };

    Ok(Json(json!({ "data": candidate })).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreCandidate {
    #[validate(required, max_length(64))]
    pub candidate_number: String,
    #[validate(required, max_length(100))]
    pub first_name: String,
    #[validate(required, max_length(100))]
    pub last_name: String,
    pub other_names: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub gender: Option<String>,
    pub candidate_type: Option<String>,
    pub programme_id: Option<Uuid>,
    pub department_id: Option<Uuid>,
    pub level_id: Option<Uuid>,
    pub entry_session_id: Option<Uuid>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<StoreCandidate>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "candidates.manage").await? {
        return Ok(response);
    }

    let existing = Candidate::query()
        .filter(Candidate::college_id.eq(college_id))
        .filter(Candidate::candidate_number.eq(form.candidate_number.clone()))
        .first()
        .await?;
    if existing.is_some() {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "Candidate number already exists for this college.",
        ));
    }

    let candidate = laravel::model::create!(Candidate {
        id: laravel::str::uuid7(),
        college_id,
        programme_id: form.programme_id,
        department_id: form.department_id,
        level_id: form.level_id,
        entry_session_id: form.entry_session_id,
        candidate_number: form.candidate_number.clone(),
        candidate_type: form
            .candidate_type
            .clone()
            .unwrap_or_else(|| "student".to_string()),
        first_name: form.first_name.clone(),
        last_name: form.last_name.clone(),
        other_names: form.other_names.clone(),
        email: form.email.clone(),
        phone: form.phone.clone(),
        gender: form.gender.clone(),
        status: "active".to_string(),
        meta: None::<laravel::db::Json<serde_json::Value>>,
    })
    .await?;

    Ok((StatusCode::CREATED, Json(json!({ "data": candidate }))).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateCandidate {
    #[validate(required, max_length(100))]
    pub first_name: String,
    #[validate(required, max_length(100))]
    pub last_name: String,
    pub other_names: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub gender: Option<String>,
    pub candidate_type: Option<String>,
    pub status: Option<String>,
    pub programme_id: Option<Uuid>,
    pub department_id: Option<Uuid>,
    pub level_id: Option<Uuid>,
    pub entry_session_id: Option<Uuid>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((college_id, candidate_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<UpdateCandidate>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "candidates.manage").await? {
        return Ok(response);
    }

    let Some(mut candidate) = Candidate::query()
        .filter(Candidate::id.eq(candidate_id))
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

    let status = normalize_status(&form.status, &candidate.status);
    let candidate_type = form
        .candidate_type
        .clone()
        .unwrap_or_else(|| candidate.candidate_type.clone());

    update!(candidate {
        first_name: form.first_name.clone(),
        last_name: form.last_name.clone(),
        other_names: form.other_names.clone(),
        email: form.email.clone(),
        phone: form.phone.clone(),
        gender: form.gender.clone(),
        candidate_type,
        status,
        programme_id: form.programme_id,
        department_id: form.department_id,
        level_id: form.level_id,
        entry_session_id: form.entry_session_id,
    })
    .await?;

    let loaded = Candidate::query()
        .filter(Candidate::id.eq(candidate_id))
        .filter(Candidate::college_id.eq(college_id))
        .with((
            Candidate::department,
            Candidate::programme,
            Candidate::level,
        ))
        .first()
        .await?
        .expect("candidate exists after update");

    Ok(Json(json!({ "data": loaded })).into_response())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((college_id, candidate_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "candidates.manage").await? {
        return Ok(response);
    }

    let Some(_candidate) = Candidate::query()
        .filter(Candidate::id.eq(candidate_id))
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

    Registration::query()
        .filter(Registration::candidate_id.eq(candidate_id))
        .filter(Registration::college_id.eq(college_id))
        .delete()
        .await?;

    Candidate::query()
        .filter(Candidate::id.eq(candidate_id))
        .filter(Candidate::college_id.eq(college_id))
        .delete()
        .await?;

    Ok(Json(json!({ "data": { "id": candidate_id, "deleted": true } })).into_response())
}

async fn resolve_programme_id(
    college_id: Uuid,
    code: Option<&str>,
    fallback: Option<Uuid>,
) -> laravel::Result<Option<Uuid>> {
    if let Some(code) = code.map(|s| s.trim()).filter(|s| !s.is_empty()) {
        if let Some(row) = Programme::query()
            .filter(Programme::college_id.eq(college_id))
            .filter(Programme::code.eq(code.to_string()))
            .first()
            .await?
        {
            return Ok(Some(row.id));
        }
    }
    Ok(fallback)
}

async fn resolve_department_id(
    college_id: Uuid,
    code: Option<&str>,
    fallback: Option<Uuid>,
) -> laravel::Result<Option<Uuid>> {
    if let Some(code) = code.map(|s| s.trim()).filter(|s| !s.is_empty()) {
        if let Some(row) = Department::query()
            .filter(Department::college_id.eq(college_id))
            .filter(Department::code.eq(code.to_string()))
            .first()
            .await?
        {
            return Ok(Some(row.id));
        }
    }
    Ok(fallback)
}

async fn resolve_level_id(
    college_id: Uuid,
    code: Option<&str>,
    fallback: Option<Uuid>,
) -> laravel::Result<Option<Uuid>> {
    if let Some(code) = code.map(|s| s.trim()).filter(|s| !s.is_empty()) {
        if let Some(row) = AcademicLevel::query()
            .filter(AcademicLevel::college_id.eq(college_id))
            .filter(AcademicLevel::code.eq(code.to_string()))
            .first()
            .await?
        {
            return Ok(Some(row.id));
        }
    }
    Ok(fallback)
}

async fn resolve_session_id(
    college_id: Uuid,
    code: Option<&str>,
    fallback: Option<Uuid>,
) -> laravel::Result<Option<Uuid>> {
    if let Some(code) = code.map(|s| s.trim()).filter(|s| !s.is_empty()) {
        if let Some(row) = AcademicSession::query()
            .filter(AcademicSession::college_id.eq(college_id))
            .filter(AcademicSession::code.eq(code.to_string()))
            .first()
            .await?
        {
            return Ok(Some(row.id));
        }
    }
    Ok(fallback)
}

pub async fn export(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<CandidateListQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
        return Ok(response);
    }

    let mut query = Candidate::query()
        .filter(Candidate::college_id.eq(college_id))
        .with((
            Candidate::department,
            Candidate::programme,
            Candidate::level,
            Candidate::entry_session,
        ))
        .order_by(Candidate::candidate_number);

    if let Some(status) = &filters.status {
        query = query.filter(Candidate::status.eq(status.clone()));
    }
    if let Some(programme_id) = filters.programme_id {
        query = query.filter(Candidate::programme_id.eq(programme_id));
    }
    if let Some(department_id) = filters.department_id {
        query = query.filter(Candidate::department_id.eq(department_id));
    }
    if let Some(level_id) = filters.level_id {
        query = query.filter(Candidate::level_id.eq(level_id));
    }
    if let Some(candidate_type) = &filters.candidate_type {
        query = query.filter(Candidate::candidate_type.eq(candidate_type.clone()));
    }
    if let Some(q) = filters.q.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let pattern = format!("%{q}%");
        query = query.filter(
            Candidate::candidate_number.like(pattern.clone())
                | Candidate::first_name.like(pattern.clone())
                | Candidate::last_name.like(pattern.clone())
                | Candidate::email.like(pattern.clone())
                | Candidate::phone.like(pattern.clone())
                | Candidate::candidate_type.like(pattern.clone())
                | Candidate::status.like(pattern),
        );
    }

    let candidates = query.get().await?;
    let header: Vec<String> = csv_util::candidate_headers()
        .into_iter()
        .map(str::to_string)
        .collect();
    let mut lines = vec![csv_util::join_row(&header)];

    for c in candidates {
        let programme_code = match &*c.programme {
            Some(p) => p.code.clone(),
            None => String::new(),
        };
        let department_code = match &*c.department {
            Some(d) => d.code.clone(),
            None => String::new(),
        };
        let level_code = match &*c.level {
            Some(l) => l.code.clone(),
            None => String::new(),
        };
        let entry_session_code = match &*c.entry_session {
            Some(s) => s.code.clone(),
            None => String::new(),
        };
        let row = vec![
            c.candidate_number.clone(),
            c.first_name.clone(),
            c.last_name.clone(),
            c.other_names.clone().unwrap_or_default(),
            c.email.clone().unwrap_or_default(),
            c.phone.clone().unwrap_or_default(),
            c.gender.clone().unwrap_or_default(),
            c.candidate_type.clone(),
            c.status.clone(),
            programme_code,
            department_code,
            level_code,
            entry_session_code,
        ];
        lines.push(csv_util::join_row(&row));
    }

    let csv = format!("{}\n", lines.join("\n"));
    Ok(Download::new(format!("candidates-{college_id}.csv"), csv).into_response())
}

pub async fn import_template(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
        return Ok(response);
    }

    let header: Vec<String> = csv_util::candidate_headers()
        .into_iter()
        .map(str::to_string)
        .collect();
    let mut lines = vec![csv_util::join_row(&header)];
    for sample in csv_util::candidate_template_rows() {
        let row: Vec<String> = sample.into_iter().map(str::to_string).collect();
        lines.push(csv_util::join_row(&row));
    }
    let csv = format!("{}\n", lines.join("\n"));
    Ok(Download::new("candidate-import-template.csv", csv).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct ImportCandidates {
    #[validate(required)]
    pub file: UploadedFile,
    pub programme_id: Option<Uuid>,
    pub department_id: Option<Uuid>,
    pub level_id: Option<Uuid>,
    pub entry_session_id: Option<Uuid>,
}

pub async fn import(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<ImportCandidates>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "candidates.manage").await? {
        return Ok(response);
    }

    let bytes = match form.file.bytes().await {
        Ok(bytes) => bytes,
        Err(_) => {
            return Ok(json_error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation_failed",
                "Could not read uploaded CSV file.",
            ));
        }
    };
    let text = String::from_utf8_lossy(&bytes);
    let rows = match csv_util::parse(&text) {
        Ok((_headers, rows)) => rows,
        Err(message) => {
            return Ok(json_error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation_failed",
                message,
            ));
        }
    };

    let mut created = 0u32;
    let mut updated = 0u32;
    let mut skipped = Vec::new();

    for row in rows {
        let Some(candidate_number) = csv_util::get(
            &row,
            &["candidate_number", "matric_number", "matric", "reg_number"],
        )
        .map(|s| s.to_string()) else {
            skipped.push(json!({
                "row": row.get("__row").cloned().unwrap_or_default(),
                "reason": "missing candidate_number",
            }));
            continue;
        };

        let Some(first_name) = csv_util::get(&row, &["first_name", "firstname", "given_name"])
            .map(|s| s.to_string())
        else {
            skipped.push(json!({
                "row": row.get("__row").cloned().unwrap_or_default(),
                "candidate_number": candidate_number,
                "reason": "missing first_name",
            }));
            continue;
        };
        let Some(last_name) = csv_util::get(&row, &["last_name", "lastname", "surname", "family_name"])
            .map(|s| s.to_string())
        else {
            skipped.push(json!({
                "row": row.get("__row").cloned().unwrap_or_default(),
                "candidate_number": candidate_number,
                "reason": "missing last_name",
            }));
            continue;
        };

        let other_names = csv_util::get(&row, &["other_names", "middle_name"]).map(|s| s.to_string());
        let email = csv_util::get(&row, &["email"]).map(|s| s.to_string());
        let phone = csv_util::get(&row, &["phone", "mobile"]).map(|s| s.to_string());
        let gender = csv_util::get(&row, &["gender"]).map(|s| s.to_string());
        let status = normalize_status(
            &csv_util::get(&row, &["status"]).map(|s| s.to_string()),
            "active",
        );
        let candidate_type = csv_util::get(&row, &["candidate_type", "type"])
            .unwrap_or("student")
            .to_string();

        let programme_id = resolve_programme_id(
            college_id,
            csv_util::get(&row, &["programme_code", "programme"]),
            form.programme_id,
        )
        .await?;
        let department_id = resolve_department_id(
            college_id,
            csv_util::get(&row, &["department_code", "department"]),
            form.department_id,
        )
        .await?;
        let level_id = resolve_level_id(
            college_id,
            csv_util::get(&row, &["level_code", "level"]),
            form.level_id,
        )
        .await?;
        let entry_session_id = resolve_session_id(
            college_id,
            csv_util::get(&row, &["entry_session_code", "session_code", "session"]),
            form.entry_session_id,
        )
        .await?;

        if let Some(mut existing) = Candidate::query()
            .filter(Candidate::college_id.eq(college_id))
            .filter(Candidate::candidate_number.eq(candidate_number.clone()))
            .first()
            .await?
        {
            let programme_id = programme_id.or(existing.programme_id);
            let department_id = department_id.or(existing.department_id);
            let level_id = level_id.or(existing.level_id);
            let entry_session_id = entry_session_id.or(existing.entry_session_id);
            update!(existing {
                first_name: first_name.clone(),
                last_name: last_name.clone(),
                other_names: other_names.clone(),
                email: email.clone(),
                phone: phone.clone(),
                gender: gender.clone(),
                status: status.clone(),
                candidate_type: candidate_type.clone(),
                programme_id: programme_id,
                department_id: department_id,
                level_id: level_id,
                entry_session_id: entry_session_id,
            })
            .await?;
            updated += 1;
        } else {
            create!(Candidate {
                id: laravel::str::uuid7(),
                college_id,
                programme_id: programme_id,
                department_id: department_id,
                level_id: level_id,
                entry_session_id: entry_session_id,
                candidate_number: candidate_number.clone(),
                candidate_type: candidate_type.clone(),
                first_name: first_name.clone(),
                last_name: last_name.clone(),
                other_names: other_names.clone(),
                email: email.clone(),
                phone: phone.clone(),
                gender: gender.clone(),
                status: status.clone(),
                meta: None::<laravel::db::Json<serde_json::Value>>,
            })
            .await?;
            created += 1;
        }
    }

    Ok(Json(json!({
        "data": {
            "created": created,
            "updated": updated,
            "skipped": skipped,
        }
    }))
    .into_response())
}

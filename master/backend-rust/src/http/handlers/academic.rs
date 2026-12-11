use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::model::update;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

use crate::models::{
    AcademicLevel, AcademicSession, Course, Department, Faculty, Programme, School, Semester, User,
};
use crate::support::api_error::json_error;
use crate::support::api_pagination;
use crate::support::rbac;
use crate::support::tenant::college_header_matches;

async fn gate(user: &User, college_id: Uuid, request: &Request) -> laravel::Result<Result<(), Response>> {
    if let Err(response) = college_header_matches(request, &college_id) {
        return Ok(Err(response));
    }
    rbac::require_college_access(user, college_id).await
}

#[laravel::query]
pub struct AcademicQuery {
    pub options: Option<String>,
    pub q: Option<String>,
    pub status: Option<String>,
    pub per_page: Option<u32>,
    pub page: Option<u32>,
}

fn options_mode(value: &Option<String>) -> bool {
    matches!(value.as_deref(), Some("1") | Some("true") | Some("True"))
}

pub async fn overview(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<AcademicQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = gate(&user, college_id, &request).await? {
        return Ok(response);
    }

    let faculties = Faculty::query()
        .filter(Faculty::college_id.eq(college_id))
        .order_by(Faculty::name)
        .get()
        .await?;
    let schools = School::query()
        .filter(School::college_id.eq(college_id))
        .order_by(School::name)
        .get()
        .await?;
    let departments = Department::query()
        .filter(Department::college_id.eq(college_id))
        .order_by(Department::name)
        .get()
        .await?;
    let programmes = Programme::query()
        .filter(Programme::college_id.eq(college_id))
        .order_by(Programme::name)
        .get()
        .await?;
    let sessions = AcademicSession::query()
        .filter(AcademicSession::college_id.eq(college_id))
        .order_by(AcademicSession::code.desc())
        .get()
        .await?;
    let semesters = Semester::query()
        .filter(Semester::college_id.eq(college_id))
        .order_by(Semester::sequence)
        .get()
        .await?;
    let levels = AcademicLevel::query()
        .filter(AcademicLevel::college_id.eq(college_id))
        .order_by(AcademicLevel::sequence)
        .get()
        .await?;
    let courses = Course::query()
        .filter(Course::college_id.eq(college_id))
        .order_by(Course::code)
        .get()
        .await?;

    // Compact option lists for forms/selects (PHP `?options=1` parity).
    if options_mode(&filters.options) {
        return Ok(Json(json!({
            "data": {
                "faculties": faculties.iter().map(|f| json!({
                    "id": f.id, "name": f.name, "status": f.status
                })).collect::<Vec<_>>(),
                "schools": schools.iter().map(|s| json!({
                    "id": s.id, "code": s.code, "name": s.name, "status": s.status
                })).collect::<Vec<_>>(),
                "departments": departments.iter().map(|d| json!({
                    "id": d.id, "code": d.code, "name": d.name, "faculty_id": d.faculty_id, "status": d.status
                })).collect::<Vec<_>>(),
                "programmes": programmes.iter().map(|p| json!({
                    "id": p.id, "code": p.code, "name": p.name, "department_id": p.department_id,
                    "award": p.award, "status": p.status
                })).collect::<Vec<_>>(),
                "sessions": sessions.iter().map(|s| json!({
                    "id": s.id, "code": s.code, "name": s.name, "is_current": s.is_current, "status": s.status
                })).collect::<Vec<_>>(),
                "semesters": semesters.iter().map(|s| json!({
                    "id": s.id, "name": s.name, "sequence": s.sequence, "status": s.status
                })).collect::<Vec<_>>(),
                "levels": levels.iter().map(|l| json!({
                    "id": l.id, "code": l.code, "name": l.name, "sequence": l.sequence, "status": l.status
                })).collect::<Vec<_>>(),
                "courses": courses.iter().map(|c| json!({
                    "id": c.id, "code": c.code, "name": c.name, "department_id": c.department_id,
                    "programme_id": c.programme_id, "level_id": c.level_id, "semester_id": c.semester_id,
                    "credit_units": c.credit_units, "status": c.status
                })).collect::<Vec<_>>(),
            }
        }))
        .into_response());
    }

    Ok(Json(json!({
        "data": {
            "faculties": faculties,
            "schools": schools,
            "departments": departments,
            "programmes": programmes,
            "sessions": sessions,
            "semesters": semesters,
            "levels": levels,
            "courses": courses,
        }
    }))
    .into_response())
}

/// `GET /colleges/{college}/academic/{entity}` — paginated entity list (AcademicView).
pub async fn list_entity(
    Authenticated(user): Authenticated<User>,
    Params((college_id, entity)): Params<(Uuid, String)>,
    Query(filters): Query<AcademicQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = gate(&user, college_id, &request).await? {
        return Ok(response);
    }

    let q = filters
        .q
        .as_ref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let status = filters.status.clone();
    let per_page = api_pagination::per_page(filters.per_page, 15, 100);
    let page = api_pagination::page(filters.page);

    let rows: Vec<Value> = match entity.as_str() {
        "faculties" => {
            let mut query = Faculty::query()
                .filter(Faculty::college_id.eq(college_id))
                .order_by(Faculty::name);
            if let Some(status) = &status {
                query = query.filter(Faculty::status.eq(status.clone()));
            }
            if let Some(q) = &q {
                let pattern = format!("%{q}%");
                query = query.filter(
                    Faculty::name.like(pattern.clone()) | Faculty::status.like(pattern),
                );
            }
            query
                .get()
                .await?
                .into_iter()
                .map(|r| json!(r))
                .collect()
        }
        "schools" => {
            let mut query = School::query()
                .filter(School::college_id.eq(college_id))
                .order_by(School::name);
            if let Some(status) = &status {
                query = query.filter(School::status.eq(status.clone()));
            }
            if let Some(q) = &q {
                let pattern = format!("%{q}%");
                query = query.filter(
                    School::code.like(pattern.clone())
                        | School::name.like(pattern.clone())
                        | School::status.like(pattern),
                );
            }
            query
                .get()
                .await?
                .into_iter()
                .map(|r| json!(r))
                .collect()
        }
        "departments" => {
            let mut query = Department::query()
                .filter(Department::college_id.eq(college_id))
                .order_by(Department::name);
            if let Some(status) = &status {
                query = query.filter(Department::status.eq(status.clone()));
            }
            if let Some(q) = &q {
                let pattern = format!("%{q}%");
                query = query.filter(
                    Department::code.like(pattern.clone())
                        | Department::name.like(pattern.clone())
                        | Department::status.like(pattern),
                );
            }
            query
                .get()
                .await?
                .into_iter()
                .map(|r| json!(r))
                .collect()
        }
        "programmes" => {
            let mut query = Programme::query()
                .filter(Programme::college_id.eq(college_id))
                .order_by(Programme::name);
            if let Some(status) = &status {
                query = query.filter(Programme::status.eq(status.clone()));
            }
            if let Some(q) = &q {
                let pattern = format!("%{q}%");
                query = query.filter(
                    Programme::code.like(pattern.clone())
                        | Programme::name.like(pattern.clone())
                        | Programme::award.like(pattern.clone())
                        | Programme::status.like(pattern),
                );
            }
            query
                .get()
                .await?
                .into_iter()
                .map(|r| json!(r))
                .collect()
        }
        "sessions" => {
            let mut query = AcademicSession::query()
                .filter(AcademicSession::college_id.eq(college_id))
                .order_by(AcademicSession::code.desc());
            if let Some(status) = &status {
                query = query.filter(AcademicSession::status.eq(status.clone()));
            }
            if let Some(q) = &q {
                let pattern = format!("%{q}%");
                query = query.filter(
                    AcademicSession::code.like(pattern.clone())
                        | AcademicSession::name.like(pattern.clone())
                        | AcademicSession::status.like(pattern),
                );
            }
            query
                .get()
                .await?
                .into_iter()
                .map(|r| json!(r))
                .collect()
        }
        "semesters" => {
            let mut query = Semester::query()
                .filter(Semester::college_id.eq(college_id))
                .order_by(Semester::sequence);
            if let Some(status) = &status {
                query = query.filter(Semester::status.eq(status.clone()));
            }
            if let Some(q) = &q {
                let pattern = format!("%{q}%");
                query = query.filter(
                    Semester::name.like(pattern.clone()) | Semester::status.like(pattern),
                );
            }
            query
                .get()
                .await?
                .into_iter()
                .map(|r| json!(r))
                .collect()
        }
        "levels" => {
            let mut query = AcademicLevel::query()
                .filter(AcademicLevel::college_id.eq(college_id))
                .order_by(AcademicLevel::sequence);
            if let Some(status) = &status {
                query = query.filter(AcademicLevel::status.eq(status.clone()));
            }
            if let Some(q) = &q {
                let pattern = format!("%{q}%");
                query = query.filter(
                    AcademicLevel::code.like(pattern.clone())
                        | AcademicLevel::name.like(pattern.clone())
                        | AcademicLevel::status.like(pattern),
                );
            }
            query
                .get()
                .await?
                .into_iter()
                .map(|r| json!(r))
                .collect()
        }
        "courses" => {
            let mut query = Course::query()
                .filter(Course::college_id.eq(college_id))
                .order_by(Course::code);
            if let Some(status) = &status {
                query = query.filter(Course::status.eq(status.clone()));
            }
            if let Some(q) = &q {
                let pattern = format!("%{q}%");
                query = query.filter(
                    Course::code.like(pattern.clone())
                        | Course::name.like(pattern.clone())
                        | Course::status.like(pattern),
                );
            }
            query
                .get()
                .await?
                .into_iter()
                .map(|r| json!(r))
                .collect()
        }
        _ => {
            return Ok(json_error(
                StatusCode::NOT_FOUND,
                "not_found",
                "Unknown academic entity.",
            ));
        }
    };

    let (page_data, meta) = api_pagination::paginate_vec(rows, page, per_page);
    Ok(Json(api_pagination::envelope(json!(page_data), meta)).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreFaculty {
    #[validate(required, max_length(255))]
    pub name: String,
}

pub async fn store_faculty(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<StoreFaculty>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "academic.manage").await? {
        return Ok(response);
    }

    let faculty = laravel::model::create!(Faculty {
        id: laravel::str::uuid7(),
        college_id,
        name: form.name.clone(),
        status: "active".to_string(),
    })
    .await?;

    Ok((StatusCode::CREATED, Json(json!({ "data": faculty }))).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreSchool {
    #[validate(required, max_length(64))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    pub faculty_id: Option<Uuid>,
}

pub async fn store_school(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<StoreSchool>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "academic.manage").await? {
        return Ok(response);
    }

    let school = laravel::model::create!(School {
        id: laravel::str::uuid7(),
        college_id,
        faculty_id: form.faculty_id,
        code: form.code.clone(),
        name: form.name.clone(),
        status: "active".to_string(),
    })
    .await?;

    Ok((StatusCode::CREATED, Json(json!({ "data": school }))).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreDepartment {
    #[validate(required, max_length(64))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    pub faculty_id: Option<Uuid>,
    pub school_id: Option<Uuid>,
}

pub async fn store_department(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<StoreDepartment>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "academic.manage").await? {
        return Ok(response);
    }

    let department = laravel::model::create!(Department {
        id: laravel::str::uuid7(),
        college_id,
        faculty_id: form.faculty_id,
        school_id: form.school_id,
        code: form.code.clone(),
        name: form.name.clone(),
        status: "active".to_string(),
    })
    .await?;

    Ok((StatusCode::CREATED, Json(json!({ "data": department }))).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreProgramme {
    #[validate(required, max_length(64))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    pub department_id: Option<Uuid>,
    pub award: Option<String>,
    pub duration_years: Option<i16>,
}

pub async fn store_programme(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<StoreProgramme>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "academic.manage").await? {
        return Ok(response);
    }

    let programme = laravel::model::create!(Programme {
        id: laravel::str::uuid7(),
        college_id,
        department_id: form.department_id,
        code: form.code.clone(),
        name: form.name.clone(),
        award: form.award.clone(),
        duration_years: form.duration_years,
        status: "active".to_string(),
    })
    .await?;

    Ok((StatusCode::CREATED, Json(json!({ "data": programme }))).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreSession {
    #[validate(required, max_length(32))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    pub is_current: Option<bool>,
}

pub async fn store_session(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<StoreSession>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "academic.manage").await? {
        return Ok(response);
    }

    let session = laravel::model::create!(AcademicSession {
        id: laravel::str::uuid7(),
        college_id,
        code: form.code.clone(),
        name: form.name.clone(),
        starts_on: None::<laravel::time::civil::Date>,
        ends_on: None::<laravel::time::civil::Date>,
        is_current: form.is_current.unwrap_or(false),
        status: "active".to_string(),
    })
    .await?;

    Ok((StatusCode::CREATED, Json(json!({ "data": session }))).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreSemester {
    #[validate(required, max_length(255))]
    pub name: String,
    pub sequence: Option<i16>,
}

pub async fn store_semester(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<StoreSemester>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "academic.manage").await? {
        return Ok(response);
    }

    let semester = laravel::model::create!(Semester {
        id: laravel::str::uuid7(),
        college_id,
        name: form.name.clone(),
        sequence: form.sequence.unwrap_or(1),
        status: "active".to_string(),
    })
    .await?;

    Ok((StatusCode::CREATED, Json(json!({ "data": semester }))).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreLevel {
    #[validate(required, max_length(32))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    pub sequence: Option<i16>,
}

pub async fn store_level(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<StoreLevel>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "academic.manage").await? {
        return Ok(response);
    }

    let level = laravel::model::create!(AcademicLevel {
        id: laravel::str::uuid7(),
        college_id,
        code: form.code.clone(),
        name: form.name.clone(),
        sequence: form.sequence.unwrap_or(100),
        status: "active".to_string(),
    })
    .await?;

    Ok((StatusCode::CREATED, Json(json!({ "data": level }))).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreCourse {
    #[validate(required, max_length(64))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    pub department_id: Option<Uuid>,
    pub programme_id: Option<Uuid>,
    pub level_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub credit_units: Option<i16>,
}

pub async fn store_course(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<StoreCourse>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "academic.manage").await? {
        return Ok(response);
    }

    let course = laravel::model::create!(Course {
        id: laravel::str::uuid7(),
        college_id,
        department_id: form.department_id,
        programme_id: form.programme_id,
        level_id: form.level_id,
        semester_id: form.semester_id,
        code: form.code.clone(),
        name: form.name.clone(),
        credit_units: form.credit_units,
        status: "active".to_string(),
    })
    .await?;

    Ok((StatusCode::CREATED, Json(json!({ "data": course }))).into_response())
}

fn normalize_status(status: &Option<String>) -> Option<String> {
    status.as_ref().map(|s| {
        if s == "inactive" {
            "inactive".to_string()
        } else {
            "active".to_string()
        }
    })
}

async fn manage_gate(
    user: &User,
    college_id: Uuid,
    request: &Request,
) -> laravel::Result<Result<(), Response>> {
    if let Err(response) = college_header_matches(request, &college_id) {
        return Ok(Err(response));
    }
    rbac::require_permission(user, college_id, "academic.manage").await
}

async fn clear_other_current_sessions(college_id: Uuid, except_id: Uuid) -> laravel::Result<()> {
    update!(AcademicSession::query()
        .filter(AcademicSession::college_id.eq(college_id))
        .filter(AcademicSession::id.ne(except_id)) {
        is_current: false,
    })
    .await?;
    Ok(())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateFaculty {
    #[validate(required, max_length(255))]
    pub name: String,
    pub status: Option<String>,
}

pub async fn update_faculty(
    Authenticated(user): Authenticated<User>,
    Params((college_id, faculty_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<UpdateFaculty>,
) -> laravel::Result<Response> {
    if let Err(response) = manage_gate(&user, college_id, form.request()).await? {
        return Ok(response);
    }

    let Some(mut faculty) = Faculty::query()
        .filter(Faculty::id.eq(faculty_id))
        .filter(Faculty::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(StatusCode::NOT_FOUND, "not_found", "Faculty not found."));
    };

    let status = normalize_status(&form.status).unwrap_or_else(|| faculty.status.clone());
    update!(faculty {
        name: form.name.clone(),
        status,
    })
    .await?;

    Ok(Json(json!({ "data": faculty })).into_response())
}

pub async fn destroy_faculty(
    Authenticated(user): Authenticated<User>,
    Params((college_id, faculty_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = manage_gate(&user, college_id, &request).await? {
        return Ok(response);
    }

    let deleted = Faculty::query()
        .filter(Faculty::id.eq(faculty_id))
        .filter(Faculty::college_id.eq(college_id))
        .delete()
        .await?;
    if deleted == 0 {
        return Ok(json_error(StatusCode::NOT_FOUND, "not_found", "Faculty not found."));
    }

    Ok(Json(json!({ "data": { "id": faculty_id, "deleted": true } })).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSchool {
    #[validate(required, max_length(64))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    pub faculty_id: Option<Uuid>,
    pub status: Option<String>,
}

pub async fn update_school(
    Authenticated(user): Authenticated<User>,
    Params((college_id, school_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<UpdateSchool>,
) -> laravel::Result<Response> {
    if let Err(response) = manage_gate(&user, college_id, form.request()).await? {
        return Ok(response);
    }

    let Some(mut school) = School::query()
        .filter(School::id.eq(school_id))
        .filter(School::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(StatusCode::NOT_FOUND, "not_found", "School not found."));
    };

    let status = normalize_status(&form.status).unwrap_or_else(|| school.status.clone());
    update!(school {
        code: form.code.clone(),
        name: form.name.clone(),
        faculty_id: form.faculty_id,
        status,
    })
    .await?;

    Ok(Json(json!({ "data": school })).into_response())
}

pub async fn destroy_school(
    Authenticated(user): Authenticated<User>,
    Params((college_id, school_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = manage_gate(&user, college_id, &request).await? {
        return Ok(response);
    }

    let deleted = School::query()
        .filter(School::id.eq(school_id))
        .filter(School::college_id.eq(college_id))
        .delete()
        .await?;
    if deleted == 0 {
        return Ok(json_error(StatusCode::NOT_FOUND, "not_found", "School not found."));
    }

    Ok(Json(json!({ "data": { "id": school_id, "deleted": true } })).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateDepartment {
    #[validate(required, max_length(64))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    pub faculty_id: Option<Uuid>,
    pub school_id: Option<Uuid>,
    pub status: Option<String>,
}

pub async fn update_department(
    Authenticated(user): Authenticated<User>,
    Params((college_id, department_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<UpdateDepartment>,
) -> laravel::Result<Response> {
    if let Err(response) = manage_gate(&user, college_id, form.request()).await? {
        return Ok(response);
    }

    let Some(mut department) = Department::query()
        .filter(Department::id.eq(department_id))
        .filter(Department::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(StatusCode::NOT_FOUND, "not_found", "Department not found."));
    };

    let status = normalize_status(&form.status).unwrap_or_else(|| department.status.clone());
    update!(department {
        code: form.code.clone(),
        name: form.name.clone(),
        faculty_id: form.faculty_id,
        school_id: form.school_id,
        status,
    })
    .await?;

    Ok(Json(json!({ "data": department })).into_response())
}

pub async fn destroy_department(
    Authenticated(user): Authenticated<User>,
    Params((college_id, department_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = manage_gate(&user, college_id, &request).await? {
        return Ok(response);
    }

    let deleted = Department::query()
        .filter(Department::id.eq(department_id))
        .filter(Department::college_id.eq(college_id))
        .delete()
        .await?;
    if deleted == 0 {
        return Ok(json_error(StatusCode::NOT_FOUND, "not_found", "Department not found."));
    }

    Ok(Json(json!({ "data": { "id": department_id, "deleted": true } })).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProgramme {
    #[validate(required, max_length(64))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    pub department_id: Option<Uuid>,
    pub award: Option<String>,
    pub duration_years: Option<i16>,
    pub status: Option<String>,
}

pub async fn update_programme(
    Authenticated(user): Authenticated<User>,
    Params((college_id, programme_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<UpdateProgramme>,
) -> laravel::Result<Response> {
    if let Err(response) = manage_gate(&user, college_id, form.request()).await? {
        return Ok(response);
    }

    let Some(mut programme) = Programme::query()
        .filter(Programme::id.eq(programme_id))
        .filter(Programme::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(StatusCode::NOT_FOUND, "not_found", "Programme not found."));
    };

    let status = normalize_status(&form.status).unwrap_or_else(|| programme.status.clone());
    update!(programme {
        code: form.code.clone(),
        name: form.name.clone(),
        department_id: form.department_id,
        award: form.award.clone(),
        duration_years: form.duration_years,
        status,
    })
    .await?;

    Ok(Json(json!({ "data": programme })).into_response())
}

pub async fn destroy_programme(
    Authenticated(user): Authenticated<User>,
    Params((college_id, programme_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = manage_gate(&user, college_id, &request).await? {
        return Ok(response);
    }

    let deleted = Programme::query()
        .filter(Programme::id.eq(programme_id))
        .filter(Programme::college_id.eq(college_id))
        .delete()
        .await?;
    if deleted == 0 {
        return Ok(json_error(StatusCode::NOT_FOUND, "not_found", "Programme not found."));
    }

    Ok(Json(json!({ "data": { "id": programme_id, "deleted": true } })).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSession {
    #[validate(required, max_length(32))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    pub is_current: Option<bool>,
    pub status: Option<String>,
}

pub async fn update_session(
    Authenticated(user): Authenticated<User>,
    Params((college_id, session_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<UpdateSession>,
) -> laravel::Result<Response> {
    if let Err(response) = manage_gate(&user, college_id, form.request()).await? {
        return Ok(response);
    }

    let Some(mut session) = AcademicSession::query()
        .filter(AcademicSession::id.eq(session_id))
        .filter(AcademicSession::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(StatusCode::NOT_FOUND, "not_found", "Session not found."));
    };

    let is_current = form.is_current.unwrap_or(session.is_current);
    if is_current {
        clear_other_current_sessions(college_id, session_id).await?;
    }
    let status = normalize_status(&form.status).unwrap_or_else(|| session.status.clone());
    update!(session {
        code: form.code.clone(),
        name: form.name.clone(),
        is_current,
        status,
    })
    .await?;

    Ok(Json(json!({ "data": session })).into_response())
}

pub async fn destroy_session(
    Authenticated(user): Authenticated<User>,
    Params((college_id, session_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = manage_gate(&user, college_id, &request).await? {
        return Ok(response);
    }

    let deleted = AcademicSession::query()
        .filter(AcademicSession::id.eq(session_id))
        .filter(AcademicSession::college_id.eq(college_id))
        .delete()
        .await?;
    if deleted == 0 {
        return Ok(json_error(StatusCode::NOT_FOUND, "not_found", "Session not found."));
    }

    Ok(Json(json!({ "data": { "id": session_id, "deleted": true } })).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSemester {
    #[validate(required, max_length(255))]
    pub name: String,
    pub sequence: Option<i16>,
    pub status: Option<String>,
}

pub async fn update_semester(
    Authenticated(user): Authenticated<User>,
    Params((college_id, semester_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<UpdateSemester>,
) -> laravel::Result<Response> {
    if let Err(response) = manage_gate(&user, college_id, form.request()).await? {
        return Ok(response);
    }

    let Some(mut semester) = Semester::query()
        .filter(Semester::id.eq(semester_id))
        .filter(Semester::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(StatusCode::NOT_FOUND, "not_found", "Semester not found."));
    };

    let status = normalize_status(&form.status).unwrap_or_else(|| semester.status.clone());
    update!(semester {
        name: form.name.clone(),
        sequence: form.sequence.unwrap_or(semester.sequence),
        status,
    })
    .await?;

    Ok(Json(json!({ "data": semester })).into_response())
}

pub async fn destroy_semester(
    Authenticated(user): Authenticated<User>,
    Params((college_id, semester_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = manage_gate(&user, college_id, &request).await? {
        return Ok(response);
    }

    let deleted = Semester::query()
        .filter(Semester::id.eq(semester_id))
        .filter(Semester::college_id.eq(college_id))
        .delete()
        .await?;
    if deleted == 0 {
        return Ok(json_error(StatusCode::NOT_FOUND, "not_found", "Semester not found."));
    }

    Ok(Json(json!({ "data": { "id": semester_id, "deleted": true } })).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateLevel {
    #[validate(required, max_length(32))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    pub sequence: Option<i16>,
    pub status: Option<String>,
}

pub async fn update_level(
    Authenticated(user): Authenticated<User>,
    Params((college_id, level_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<UpdateLevel>,
) -> laravel::Result<Response> {
    if let Err(response) = manage_gate(&user, college_id, form.request()).await? {
        return Ok(response);
    }

    let Some(mut level) = AcademicLevel::query()
        .filter(AcademicLevel::id.eq(level_id))
        .filter(AcademicLevel::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(StatusCode::NOT_FOUND, "not_found", "Level not found."));
    };

    let status = normalize_status(&form.status).unwrap_or_else(|| level.status.clone());
    update!(level {
        code: form.code.clone(),
        name: form.name.clone(),
        sequence: form.sequence.unwrap_or(level.sequence),
        status,
    })
    .await?;

    Ok(Json(json!({ "data": level })).into_response())
}

pub async fn destroy_level(
    Authenticated(user): Authenticated<User>,
    Params((college_id, level_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = manage_gate(&user, college_id, &request).await? {
        return Ok(response);
    }

    let deleted = AcademicLevel::query()
        .filter(AcademicLevel::id.eq(level_id))
        .filter(AcademicLevel::college_id.eq(college_id))
        .delete()
        .await?;
    if deleted == 0 {
        return Ok(json_error(StatusCode::NOT_FOUND, "not_found", "Level not found."));
    }

    Ok(Json(json!({ "data": { "id": level_id, "deleted": true } })).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateCourse {
    #[validate(required, max_length(64))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    pub department_id: Option<Uuid>,
    pub programme_id: Option<Uuid>,
    pub level_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub credit_units: Option<i16>,
    pub status: Option<String>,
}

pub async fn update_course(
    Authenticated(user): Authenticated<User>,
    Params((college_id, course_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<UpdateCourse>,
) -> laravel::Result<Response> {
    if let Err(response) = manage_gate(&user, college_id, form.request()).await? {
        return Ok(response);
    }

    let Some(mut course) = Course::query()
        .filter(Course::id.eq(course_id))
        .filter(Course::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(StatusCode::NOT_FOUND, "not_found", "Course not found."));
    };

    let status = normalize_status(&form.status).unwrap_or_else(|| course.status.clone());
    update!(course {
        code: form.code.clone(),
        name: form.name.clone(),
        department_id: form.department_id,
        programme_id: form.programme_id,
        level_id: form.level_id,
        semester_id: form.semester_id,
        credit_units: form.credit_units,
        status,
    })
    .await?;

    Ok(Json(json!({ "data": course })).into_response())
}

pub async fn destroy_course(
    Authenticated(user): Authenticated<User>,
    Params((college_id, course_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = manage_gate(&user, college_id, &request).await? {
        return Ok(response);
    }

    let deleted = Course::query()
        .filter(Course::id.eq(course_id))
        .filter(Course::college_id.eq(college_id))
        .delete()
        .await?;
    if deleted == 0 {
        return Ok(json_error(StatusCode::NOT_FOUND, "not_found", "Course not found."));
    }

    Ok(Json(json!({ "data": { "id": course_id, "deleted": true } })).into_response())
}

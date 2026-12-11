use std::collections::{HashMap, HashSet};

use laravel::auth::Authenticated;
use laravel::db::Json as DbJson;
use laravel::http::Request;
use laravel::model::update;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

use crate::models::{
    CentreCollegeAuthorization, CentrePackageAcknowledgement, CentreSyncInboundEvent, College,
    Examination, ExaminationCentre, ExaminationPackage, ExaminationWorkflowEvent, User,
};
use crate::support::api_error::json_error;
use crate::support::api_pagination;
use crate::support::examination_presenter;
use crate::support::examination_service;
use crate::support::question_service::parse_marks;
use crate::support::rbac;
use crate::support::tenant::college_header_matches;

fn payload_exam_ref(payload: &Value) -> Option<String> {
    payload
        .get("examination_id")
        .or_else(|| payload.get("exam_id"))
        .or_else(|| payload.get("examinationId"))
        .and_then(|v| v.as_str().map(|s| s.to_string()).or_else(|| v.as_u64().map(|n| n.to_string())))
}

fn payload_package_ref(payload: &Value) -> Option<String> {
    payload
        .get("package_id")
        .or_else(|| payload.get("packageId"))
        .and_then(|v| v.as_str().map(|s| s.to_string()))
}

/// Centre pull (package ack) + inbound result/attendance events for list rows.
async fn centre_sync_by_exam(
    college_id: Uuid,
    exams: &[Examination],
) -> laravel::Result<HashMap<Uuid, Value>> {
    let mut out = HashMap::new();
    if exams.is_empty() {
        return Ok(out);
    }

    let exam_ids: Vec<Uuid> = exams.iter().map(|e| e.id).collect();
    let exam_id_set: HashSet<Uuid> = exam_ids.iter().copied().collect();

    let packages = ExaminationPackage::query()
        .filter(ExaminationPackage::college_id.eq(college_id))
        .filter(ExaminationPackage::examination_id.is_in(exam_ids))
        .get()
        .await?;

    let mut packages_by_exam: HashMap<Uuid, Vec<&ExaminationPackage>> = HashMap::new();
    let mut package_ids = Vec::new();
    let mut package_to_exam: HashMap<Uuid, Uuid> = HashMap::new();
    for pkg in &packages {
        package_ids.push(pkg.id);
        package_to_exam.insert(pkg.id, pkg.examination_id);
        packages_by_exam
            .entry(pkg.examination_id)
            .or_default()
            .push(pkg);
    }

    let acks = if package_ids.is_empty() {
        Vec::new()
    } else {
        CentrePackageAcknowledgement::query()
            .filter(CentrePackageAcknowledgement::package_id.is_in(package_ids.clone()))
            .get()
            .await?
    };

    let mut acked_centres_by_exam: HashMap<Uuid, HashSet<Uuid>> = HashMap::new();
    let mut ack_count_by_exam: HashMap<Uuid, u32> = HashMap::new();
    let mut pull_times_by_exam: HashMap<Uuid, u32> = HashMap::new();
    for ack in &acks {
        if let Some(exam_id) = package_to_exam.get(&ack.package_id) {
            acked_centres_by_exam
                .entry(*exam_id)
                .or_default()
                .insert(ack.centre_id);
            *ack_count_by_exam.entry(*exam_id).or_default() += 1;
            let pulls = if ack.pull_count > 0 {
                ack.pull_count as u32
            } else {
                1
            };
            *pull_times_by_exam.entry(*exam_id).or_default() += pulls;
        }
    }

    let owned = ExaminationCentre::query()
        .filter(ExaminationCentre::owner_college_id.eq(college_id))
        .get()
        .await?;
    let auths = CentreCollegeAuthorization::query()
        .filter(CentreCollegeAuthorization::college_id.eq(college_id))
        .get()
        .await?;
    let mut centre_ids: HashSet<Uuid> = owned.iter().map(|c| c.id).collect();
    for a in &auths {
        centre_ids.insert(a.centre_id);
    }
    let centre_id_list: Vec<Uuid> = centre_ids.into_iter().collect();

    let inbound = if centre_id_list.is_empty() {
        Vec::new()
    } else {
        CentreSyncInboundEvent::query()
            .filter(CentreSyncInboundEvent::centre_id.is_in(centre_id_list))
            .get()
            .await?
    };

    let mut result_events_by_exam: HashMap<Uuid, u32> = HashMap::new();
    let mut result_types_by_exam: HashMap<Uuid, HashMap<String, u32>> = HashMap::new();
    for event in &inbound {
        let entity = event.entity_type.to_ascii_lowercase();
        let looks_like_return = matches!(
            entity.as_str(),
            "attendance"
                | "result"
                | "results"
                | "attempt"
                | "attempts"
                | "score"
                | "scores"
                | "candidate_result"
                | "exam_result"
        ) || entity.contains("result")
            || entity.contains("attempt")
            || entity.contains("score")
            || entity.contains("attendance");
        if !looks_like_return {
            continue;
        }

        let mut exam_id = payload_exam_ref(&event.payload)
            .and_then(|s| s.parse::<Uuid>().ok())
            .filter(|id| exam_id_set.contains(id));
        if exam_id.is_none() {
            if let Some(pkg_id) = payload_package_ref(&event.payload).and_then(|s| s.parse::<Uuid>().ok())
            {
                exam_id = package_to_exam.get(&pkg_id).copied();
            }
        }
        let Some(exam_id) = exam_id else {
            continue;
        };

        *result_events_by_exam.entry(exam_id).or_default() += 1;
        *result_types_by_exam
            .entry(exam_id)
            .or_default()
            .entry(event.entity_type.clone())
            .or_default() += 1;
    }

    for exam in exams {
        let pkgs = packages_by_exam.get(&exam.id).cloned().unwrap_or_default();
        let package_count = pkgs.len() as u32;
        let distributed_at = pkgs
            .iter()
            .filter_map(|p| p.distributed_at)
            .max_by_key(|t| t.to_string());
        let acked_centres = acked_centres_by_exam
            .get(&exam.id)
            .map(|s| s.len() as u32)
            .unwrap_or(0);
        let ack_count = ack_count_by_exam.get(&exam.id).copied().unwrap_or(0);
        let pull_times = pull_times_by_exam.get(&exam.id).copied().unwrap_or(0);

        let pull_status = if package_count == 0 {
            if matches!(exam.status.as_str(), "published" | "approved") {
                "awaiting_package"
            } else {
                "not_ready"
            }
        } else if acked_centres > 0 || distributed_at.is_some() || pull_times > 0 {
            "pulled"
        } else {
            "not_pulled"
        };

        let result_events = result_events_by_exam.get(&exam.id).copied().unwrap_or(0);
        let result_status = if result_events > 0 {
            "received"
        } else {
            "none"
        };
        let by_type = result_types_by_exam
            .get(&exam.id)
            .cloned()
            .unwrap_or_default();

        out.insert(
            exam.id,
            json!({
                "centre_pull": {
                    "status": pull_status,
                    "packages": package_count,
                    "acked_centres": acked_centres,
                    "acknowledgements": ack_count,
                    "pulls": pull_times,
                    "distributed_at": distributed_at,
                },
                "centre_results": {
                    "status": result_status,
                    "events": result_events,
                    "pushes": result_events,
                    "by_type": by_type,
                },
            }),
        );
    }

    Ok(out)
}

#[laravel::query]
pub struct ExamListQuery {
    pub q: Option<String>,
    pub status: Option<String>,
    pub purpose: Option<String>,
    pub per_page: Option<u32>,
    pub page: Option<u32>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<ExamListQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
        return Ok(response);
    }
    let mut query = Examination::query()
        .filter(Examination::college_id.eq(college_id))
        .order_by(Examination::created_at.desc());
    if let Some(status) = &filters.status {
        query = query.filter(Examination::status.eq(status.clone()));
    }
    if let Some(purpose) = filters
        .purpose
        .as_ref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
    {
        let purpose = examination_service::normalize_purpose(Some(purpose));
        query = query.filter(Examination::purpose.eq(purpose));
    }
    if let Some(q) = filters.q.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let pattern = format!("%{q}%");
        query = query.filter(Examination::title.like(pattern));
    }
    let exams = query.get().await?;
    let sync = centre_sync_by_exam(college_id, &exams).await?;
    let data: Vec<Value> = exams
        .iter()
        .map(|exam| {
            let mut row = examination_presenter::summary(exam);
            if let Some(obj) = row.as_object_mut() {
                if let Some(extra) = sync.get(&exam.id) {
                    if let Some(extra_obj) = extra.as_object() {
                        for (k, v) in extra_obj {
                            obj.insert(k.clone(), v.clone());
                        }
                    }
                }
            }
            row
        })
        .collect();
    let per_page = api_pagination::per_page(filters.per_page, 10, 50);
    let page = api_pagination::page(filters.page);
    let (page_data, meta) = api_pagination::paginate_vec(data, page, per_page);
    Ok(Json(api_pagination::envelope(json!(page_data), meta)).into_response())
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params((college_id, exam_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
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
    let (_, sections, items, pools) = examination_service::load_exam_graph(exam.id).await?;
    Ok(Json(json!({
        "data": examination_presenter::admin(&exam, &sections, &items, &pools)
    }))
    .into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreExam {
    #[validate(required, max_length(255))]
    pub title: String,
    pub purpose: Option<String>,
    pub duration_minutes: Option<i32>,
    pub shuffle_questions: Option<bool>,
    pub shuffle_options: Option<bool>,
    pub assigned_centres: Option<Value>,
    pub course_id: Option<Uuid>,
    pub department_id: Option<Uuid>,
    pub session_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub instructions: Option<String>,
    pub attempt_limit: Option<i16>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<StoreExam>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "exams.create").await? {
        return Ok(response);
    }
    let data = examination_service::create_exam(
        college_id,
        &user,
        form.title.clone(),
        form.purpose.clone(),
        form.duration_minutes.unwrap_or(60),
        form.shuffle_questions.unwrap_or(false),
        form.shuffle_options.unwrap_or(false),
        form.assigned_centres.clone(),
        form.course_id,
        form.department_id,
        form.session_id,
        form.semester_id,
        form.instructions.clone(),
        form.attempt_limit.unwrap_or(1),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(json!({ "data": data }))).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateExam {
    pub title: Option<String>,
    pub purpose: Option<String>,
    pub description: Option<String>,
    pub instructions: Option<String>,
    pub course_id: Option<Uuid>,
    pub department_id: Option<Uuid>,
    pub session_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub duration_minutes: Option<i32>,
    pub negative_marking: Option<bool>,
    pub negative_mark_value: Option<f64>,
    pub attempt_limit: Option<i16>,
    pub shuffle_questions: Option<bool>,
    pub shuffle_options: Option<bool>,
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
    pub assigned_centres: Option<Value>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((college_id, exam_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<UpdateExam>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "exams.edit").await? {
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

    match examination_service::update_exam(
        exam,
        &user,
        examination_service::ExamSettingsUpdate {
            title: form.title.clone(),
            purpose: form.purpose.clone(),
            description: form.description.clone(),
            instructions: form.instructions.clone(),
            course_id: form.course_id,
            department_id: form.department_id,
            session_id: form.session_id,
            semester_id: form.semester_id,
            duration_minutes: form.duration_minutes,
            negative_marking: form.negative_marking,
            negative_mark_value: form.negative_mark_value.map(|m| parse_marks(Some(m))),
            attempt_limit: form.attempt_limit,
            shuffle_questions: form.shuffle_questions,
            shuffle_options: form.shuffle_options,
            starts_at: form.starts_at.clone(),
            ends_at: form.ends_at.clone(),
            assigned_centres: form.assigned_centres.clone(),
        },
    )
    .await?
    {
        Ok(data) => Ok(Json(json!({ "data": data })).into_response()),
        Err(message) => Ok(json_error(StatusCode::CONFLICT, "conflict", message)),
    }
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((college_id, exam_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "exams.edit").await? {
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

    match examination_service::delete_exam(exam).await? {
        Ok(()) => Ok(Json(json!({ "data": { "id": exam_id, "deleted": true } })).into_response()),
        Err(message) => Ok(json_error(StatusCode::CONFLICT, "conflict", message)),
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct AddItems {
    #[validate(required)]
    pub items: Vec<AddItemRow>,
}

#[laravel::input]
#[validate(anyone)]
pub struct AddItemRow {
    #[validate(required)]
    pub question_id: Uuid,
    pub section_id: Option<Uuid>,
    pub marks: Option<f64>,
}

pub async fn add_items(
    Authenticated(user): Authenticated<User>,
    Params((college_id, exam_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<AddItems>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "exams.edit").await? {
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
    let rows = form
        .items
        .iter()
        .map(|r| {
            (
                r.question_id,
                r.section_id,
                r.marks.map(|m| parse_marks(Some(m))),
            )
        })
        .collect();
    match examination_service::add_items(exam, rows).await? {
        Ok(data) => Ok(Json(json!({ "data": data })).into_response()),
        Err(message) => Ok(json_error(StatusCode::CONFLICT, "conflict", message)),
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct AddPool {
    pub section_id: Option<Uuid>,
    pub bank_id: Option<Uuid>,
    pub topic_id: Option<Uuid>,
    pub difficulty: Option<String>,
    pub pick_count: Option<i16>,
    pub marks_each: Option<f64>,
    pub title: Option<String>,
}

pub async fn add_pool(
    Authenticated(user): Authenticated<User>,
    Params((college_id, exam_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<AddPool>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "exams.edit").await? {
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
    match examination_service::add_pool(
        exam,
        form.section_id,
        form.bank_id,
        form.topic_id,
        form.difficulty.clone(),
        form.pick_count.unwrap_or(1),
        form.marks_each.map(|m| parse_marks(Some(m))),
        form.title.clone(),
    )
    .await?
    {
        Ok(data) => Ok((StatusCode::CREATED, Json(json!({ "data": data }))).into_response()),
        Err(message) => Ok(json_error(StatusCode::CONFLICT, "conflict", message)),
    }
}

pub async fn remove_item(
    Authenticated(user): Authenticated<User>,
    Params((college_id, exam_id, item_id)): Params<(Uuid, Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "exams.edit").await? {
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
    match examination_service::remove_item(exam, item_id).await? {
        Ok(data) => Ok(Json(json!({ "data": data })).into_response()),
        Err(message) => {
            let status = if message.contains("not found") {
                StatusCode::NOT_FOUND
            } else {
                StatusCode::CONFLICT
            };
            Ok(json_error(status, if status == StatusCode::NOT_FOUND { "not_found" } else { "conflict" }, message))
        }
    }
}

pub async fn remove_pool(
    Authenticated(user): Authenticated<User>,
    Params((college_id, exam_id, pool_id)): Params<(Uuid, Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "exams.edit").await? {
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
    match examination_service::remove_pool(exam, pool_id).await? {
        Ok(data) => Ok(Json(json!({ "data": data })).into_response()),
        Err(message) => {
            let status = if message.contains("not found") {
                StatusCode::NOT_FOUND
            } else {
                StatusCode::CONFLICT
            };
            Ok(json_error(status, if status == StatusCode::NOT_FOUND { "not_found" } else { "conflict" }, message))
        }
    }
}

pub async fn preview(
    Authenticated(user): Authenticated<User>,
    Params((college_id, exam_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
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
    let (_, sections, items, pools) = examination_service::load_exam_graph(exam.id).await?;
    Ok(Json(json!({
        "data": examination_presenter::preview(&exam, &sections, &items, &pools)
    }))
    .into_response())
}

pub async fn submit(
    Authenticated(user): Authenticated<User>,
    Params((college_id, exam_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "exams.submit").await? {
        return Ok(response);
    }
    let college = College::find(college_id).await?.expect("college");
    let mode = examination_service::workflow_mode(&college.settings);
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
    // Direct workflow: submit is publish — never leave exams parked in the queue.
    if mode == "direct" {
        match examination_service::publish(exam, &user, &college.settings, true).await? {
            Ok((examination, package)) => Ok(Json(json!({
                "data": {
                    "examination": examination,
                    "package": package,
                }
            }))
            .into_response()),
            Err(message) => Ok(json_error(StatusCode::CONFLICT, "conflict", &message)),
        }
    } else {
        match examination_service::submit(exam, &user).await? {
            Ok(data) => Ok(Json(json!({ "data": data })).into_response()),
            Err(message) => {
                Ok(json_error(StatusCode::UNPROCESSABLE_ENTITY, "validation_failed", &message))
            }
        }
    }
}

pub async fn start_review(
    Authenticated(user): Authenticated<User>,
    Params((college_id, exam_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "exams.review").await? {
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
    match examination_service::start_review(exam, &user).await? {
        Ok(data) => Ok(Json(json!({ "data": data })).into_response()),
        Err(message) => Ok(json_error(StatusCode::CONFLICT, "conflict", message)),
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReturnExam {
    #[validate(required)]
    pub reason: String,
}

pub async fn return_exam(
    Authenticated(user): Authenticated<User>,
    Params((college_id, exam_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<ReturnExam>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "exams.review").await? {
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
    match examination_service::return_exam(exam, &user, form.reason.clone()).await? {
        Ok(data) => Ok(Json(json!({ "data": data })).into_response()),
        Err(message) => Ok(json_error(StatusCode::CONFLICT, "conflict", message)),
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct ApproveExam {
    pub notes: Option<String>,
}

pub async fn approve(
    Authenticated(user): Authenticated<User>,
    Params((college_id, exam_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<ApproveExam>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "exams.approve").await? {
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
    match examination_service::approve(exam, &user, form.notes.clone()).await? {
        Ok(data) => Ok(Json(json!({ "data": data })).into_response()),
        Err(message) => Ok(json_error(StatusCode::CONFLICT, "conflict", &message)),
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct PublishExam {
    pub direct: Option<bool>,
}

pub async fn publish(
    Authenticated(user): Authenticated<User>,
    Params((college_id, exam_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<PublishExam>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    let college = College::find(college_id).await?.expect("college");
    let mode = examination_service::workflow_mode(&college.settings);
    let can_publish = rbac::has_permission_in_college(&user, college_id, "exams.publish").await?;
    // Direct workflow: authors with submit may publish without a separate publish role.
    let can_direct_publish = mode == "direct"
        && rbac::has_permission_in_college(&user, college_id, "exams.submit").await?;
    if !can_publish && !can_direct_publish {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "forbidden",
            "Missing examination publish permission.",
        ));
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
    let force_direct = form.direct.unwrap_or(false) || mode == "direct";
    match examination_service::publish(exam, &user, &college.settings, force_direct).await? {
        Ok((examination, package)) => Ok(Json(json!({
            "data": {
                "examination": examination,
                "package": package,
            }
        }))
        .into_response()),
        Err(message) => Ok(json_error(StatusCode::CONFLICT, "conflict", &message)),
    }
}

pub async fn unpublish(
    Authenticated(user): Authenticated<User>,
    Params((college_id, exam_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "exams.publish").await? {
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
    match examination_service::unpublish(exam, &user).await? {
        Ok(examination) => Ok(Json(json!({ "data": { "examination": examination } })).into_response()),
        Err(message) => Ok(json_error(StatusCode::CONFLICT, "conflict", &message)),
    }
}

#[laravel::query]
pub struct PackageListQuery {
    pub examination_id: Option<Uuid>,
    pub per_page: Option<u32>,
    pub page: Option<u32>,
}

pub async fn packages_index(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<PackageListQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
        return Ok(response);
    }
    let mut packages_query = ExaminationPackage::query()
        .filter(ExaminationPackage::college_id.eq(college_id))
        .order_by(ExaminationPackage::created_at.desc());
    if let Some(examination_id) = filters.examination_id {
        packages_query = packages_query.filter(ExaminationPackage::examination_id.eq(examination_id));
    }
    let packages = packages_query.get().await?;
    let exam_ids: Vec<Uuid> = packages.iter().map(|p| p.examination_id).collect();
    let exams = if exam_ids.is_empty() {
        Vec::new()
    } else {
        Examination::query()
            .filter(Examination::college_id.eq(college_id))
            .get()
            .await?
            .into_iter()
            .filter(|e| exam_ids.contains(&e.id))
            .collect::<Vec<_>>()
    };
    let data: Vec<Value> = packages
        .iter()
        .map(|pkg| {
            let exam = exams.iter().find(|e| e.id == pkg.examination_id);
            examination_presenter::package(pkg, exam)
        })
        .collect();
    let per_page = api_pagination::per_page(filters.per_page, 20, 50);
    let page = api_pagination::page(filters.page);
    let (page_data, meta) = api_pagination::paginate_vec(data, page, per_page);
    Ok(Json(api_pagination::envelope(json!(page_data), meta)).into_response())
}

pub async fn packages_show(
    Authenticated(user): Authenticated<User>,
    Params((college_id, package_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
        return Ok(response);
    }
    let Some(pkg) = ExaminationPackage::query()
        .filter(ExaminationPackage::id.eq(package_id))
        .filter(ExaminationPackage::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Examination package not found.",
        ));
    };
    let exam = Examination::query()
        .filter(Examination::id.eq(pkg.examination_id))
        .filter(Examination::college_id.eq(college_id))
        .first()
        .await?;
    Ok(Json(json!({
        "data": examination_presenter::package(&pkg, exam.as_ref())
    }))
    .into_response())
}

pub async fn packages_distribute(
    Authenticated(user): Authenticated<User>,
    Params((college_id, package_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "exams.publish").await? {
        return Ok(response);
    }
    let Some(mut pkg) = ExaminationPackage::query()
        .filter(ExaminationPackage::id.eq(package_id))
        .filter(ExaminationPackage::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Examination package not found.",
        ));
    };
    if pkg.status == "distributed" && pkg.distributed_at.is_some() {
        let exam = Examination::query()
            .filter(Examination::id.eq(pkg.examination_id))
            .first()
            .await?;
        return Ok(Json(json!({
            "data": examination_presenter::package(&pkg, exam.as_ref())
        }))
        .into_response());
    }
    update!(pkg {
        status: "distributed".to_string(),
        distributed_at: Some(laravel::now()),
    })
    .await?;
    let exam = Examination::query()
        .filter(Examination::id.eq(pkg.examination_id))
        .first()
        .await?;
    Ok(Json(json!({
        "data": examination_presenter::package(&pkg, exam.as_ref())
    }))
    .into_response())
}

#[laravel::query]
pub struct QueueListQuery {
    pub q: Option<String>,
    pub status: Option<String>,
    pub per_page: Option<u32>,
    pub page: Option<u32>,
}

pub async fn queue(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<QueueListQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    let can = rbac::has_permission_in_college(&user, college_id, "exams.review").await?
        || rbac::has_permission_in_college(&user, college_id, "exams.approve").await?
        || rbac::has_permission_in_college(&user, college_id, "exams.publish").await?;
    if !can {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "forbidden",
            "Missing examination queue permission.",
        ));
    }
    let mut query = Examination::query()
        .filter(Examination::college_id.eq(college_id))
        .order_by(Examination::updated_at.desc());
    if let Some(status) = filters.status.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        query = query.filter(Examination::status.eq(status.to_string()));
    } else {
        query = query.filter(
            Examination::status.eq("submitted".to_string())
                | Examination::status.eq("in_review".to_string())
                | Examination::status.eq("returned".to_string())
                | Examination::status.eq("approved".to_string()),
        );
    }
    if let Some(q) = filters.q.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let pattern = format!("%{q}%");
        query = query.filter(Examination::title.like(pattern));
    }
    let exams = query.get().await?;
    let data: Vec<Value> = exams.iter().map(examination_presenter::summary).collect();
    let per_page = api_pagination::per_page(filters.per_page, 20, 50);
    let page = api_pagination::page(filters.page);
    let (page_data, page_meta) = api_pagination::paginate_vec(data, page, per_page);
    let college = College::find(college_id).await?;
    let settings = college.as_ref().and_then(|c| c.settings.clone());
    let mode = examination_service::workflow_mode(&settings);
    let departmental = examination_service::requires_departmental_review(&settings);
    let mut meta = page_meta;
    if let Some(obj) = meta.as_object_mut() {
        obj.insert("workflow_mode".into(), json!(mode));
        obj.insert("requires_departmental_review".into(), json!(departmental));
    }
    Ok(Json(api_pagination::envelope(json!(page_data), meta)).into_response())
}

pub async fn workflow_show(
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
    let Some(college) = College::find(college_id).await? else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "College not found.",
        ));
    };
    let mode = examination_service::workflow_mode(&college.settings);
    Ok(Json(json!({
        "data": {
            "mode": mode,
            "requires_departmental_review": examination_service::requires_departmental_review(&college.settings),
        }
    }))
    .into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateWorkflow {
    #[validate(required)]
    pub mode: String,
}

pub async fn workflow_update(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<UpdateWorkflow>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "exams.publish").await? {
        return Ok(response);
    }
    let mode = form.mode.trim().to_ascii_lowercase();
    if !matches!(mode.as_str(), "approval" | "direct" | "departmental") {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "Workflow mode must be approval, direct, or departmental.",
        ));
    }
    let Some(mut college) = College::find(college_id).await? else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "College not found.",
        ));
    };
    let mut settings = college
        .settings
        .as_ref()
        .map(|j| (**j).clone())
        .unwrap_or_else(|| json!({}));
    if let Some(obj) = settings.as_object_mut() {
        let mut workflow = obj
            .get("exam_workflow")
            .cloned()
            .unwrap_or_else(|| json!({}));
        if let Some(wf) = workflow.as_object_mut() {
            wf.insert("mode".into(), json!(mode));
        } else {
            workflow = json!({ "mode": mode });
        }
        obj.insert("exam_workflow".into(), workflow);
    }
    update!(college {
        settings: Some(DbJson(settings)),
    })
    .await?;
    Ok(Json(json!({
        "data": {
            "mode": mode,
            "requires_departmental_review": mode == "departmental",
        }
    }))
    .into_response())
}

pub async fn workflow_events(
    Authenticated(user): Authenticated<User>,
    Params((college_id, exam_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
        return Ok(response);
    }
    let Some(_) = Examination::query()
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
    let events = ExaminationWorkflowEvent::query()
        .filter(ExaminationWorkflowEvent::examination_id.eq(exam_id))
        .filter(ExaminationWorkflowEvent::college_id.eq(college_id))
        .order_by(ExaminationWorkflowEvent::created_at.desc())
        .get()
        .await?;
    let data: Vec<Value> = events
        .iter()
        .map(examination_presenter::workflow_event)
        .collect();
    Ok(Json(json!({ "data": data })).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct AssignCentres {
    pub assigned_centres: Option<Value>,
    pub centre_ids: Option<Vec<Uuid>>,
}

pub async fn assign_centres(
    Authenticated(user): Authenticated<User>,
    Params((college_id, exam_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<AssignCentres>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "exams.create").await? {
        return Ok(response);
    }
    let Some(mut exam) = Examination::query()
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
    if matches!(exam.status.as_str(), "published") {
        return Ok(json_error(
            StatusCode::CONFLICT,
            "conflict",
            "Cannot change centre assignment after publish.",
        ));
    }

    let assigned = if let Some(centres) = &form.assigned_centres {
        if crate::support::centre_service::assigned_centres_missing(&Some(centres.clone())) {
            match crate::support::centre_service::home_centre_assignment(college_id).await? {
                Some(home) => json!([home]),
                None => centres.clone(),
            }
        } else {
            centres.clone()
        }
    } else if let Some(ids) = &form.centre_ids {
        let available = crate::support::centre_service::centres_for_college(college_id).await?;
        let rows: Vec<Value> = ids
            .iter()
            .filter_map(|id| {
                available
                    .iter()
                    .find(|c| c.get("id") == Some(&json!(id)))
                    .map(|c| {
                        json!({
                            "id": c["id"],
                            "code": c["code"],
                            "name": c["name"],
                        })
                    })
            })
            .collect();
        if rows.is_empty() {
            match crate::support::centre_service::home_centre_assignment(college_id).await? {
                Some(home) => json!([home]),
                None => json!([]),
            }
        } else {
            json!(rows)
        }
    } else {
        match crate::support::centre_service::home_centre_assignment(college_id).await? {
            Some(home) => json!([home]),
            None => json!([]),
        }
    };

    update!(exam {
        assigned_centres: Some(DbJson(assigned)),
        updated_by: Some(user.id),
    })
    .await?;
    let (_, sections, items, pools) = examination_service::load_exam_graph(exam.id).await?;
    Ok(Json(json!({
        "data": examination_presenter::admin(&exam, &sections, &items, &pools)
    }))
    .into_response())
}

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::model::update;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

use crate::models::{Question, QuestionBank, QuestionTopic, User};
use crate::support::api_error::json_error;
use crate::support::api_pagination;
use crate::support::rbac;
use crate::support::tenant::college_header_matches;

async fn bank_with_counts(bank: QuestionBank) -> laravel::Result<Value> {
    let questions_count = Question::query()
        .filter(Question::bank_id.eq(bank.id))
        .filter(Question::college_id.eq(bank.college_id))
        .filter(Question::is_latest.eq(true))
        .get()
        .await?
        .len();
    let topics_count = QuestionTopic::query()
        .filter(QuestionTopic::bank_id.eq(bank.id))
        .filter(QuestionTopic::college_id.eq(bank.college_id))
        .get()
        .await?
        .len();
    let mut row = serde_json::to_value(&bank).unwrap_or_else(|_| json!({}));
    if let Some(obj) = row.as_object_mut() {
        obj.insert("questions_count".into(), json!(questions_count));
        obj.insert("topics_count".into(), json!(topics_count));
    }
    Ok(row)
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

#[laravel::query]
pub struct BankQuery {
    pub q: Option<String>,
    pub status: Option<String>,
    pub options: Option<String>,
    pub legacy: Option<String>,
    pub per_page: Option<u32>,
    pub page: Option<u32>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<BankQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
        return Ok(response);
    }

    let options_mode = matches!(filters.options.as_deref(), Some("1") | Some("true"))
        || matches!(filters.legacy.as_deref(), Some("1") | Some("true"));

    let mut banks_q = QuestionBank::query()
        .filter(QuestionBank::college_id.eq(college_id))
        .order_by(QuestionBank::name);
    if let Some(status) = &filters.status {
        banks_q = banks_q.filter(QuestionBank::status.eq(status.clone()));
    }
    if let Some(q) = filters.q.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let pattern = format!("%{q}%");
        banks_q = banks_q.filter(QuestionBank::name.like(pattern));
    }
    let banks = banks_q.get().await?;

    if options_mode {
        let topics = QuestionTopic::query()
            .filter(QuestionTopic::college_id.eq(college_id))
            .order_by(QuestionTopic::name)
            .get()
            .await?;
        return Ok(Json(json!({
            "data": {
                "banks": banks,
                "topics": topics,
            }
        }))
        .into_response());
    }

    let mut rows = Vec::with_capacity(banks.len());
    for bank in banks {
        rows.push(bank_with_counts(bank).await?);
    }

    let per_page = api_pagination::per_page(filters.per_page, 15, 100);
    let page = api_pagination::page(filters.page);
    let (page_data, meta) = api_pagination::paginate_vec(rows, page, per_page);
    Ok(Json(api_pagination::envelope(json!(page_data), meta)).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreBank {
    #[validate(required, max_length(255))]
    pub name: String,
    pub description: Option<String>,
    pub department_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub status: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<StoreBank>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "questions.create").await? {
        return Ok(response);
    }

    let bank = laravel::model::create!(QuestionBank {
        id: laravel::str::uuid7(),
        college_id,
        department_id: form.department_id,
        course_id: form.course_id,
        name: form.name.clone(),
        description: form.description.clone(),
        status: form
            .status
            .clone()
            .unwrap_or_else(|| "active".to_string()),
    })
    .await?;

    Ok((StatusCode::CREATED, Json(json!({ "data": bank }))).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreTopic {
    #[validate(required, max_length(255))]
    pub name: String,
    pub bank_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub parent_id: Option<Uuid>,
}

pub async fn store_topic(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<StoreTopic>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "questions.create").await? {
        return Ok(response);
    }

    let topic = laravel::model::create!(QuestionTopic {
        id: laravel::str::uuid7(),
        college_id,
        bank_id: form.bank_id,
        course_id: form.course_id,
        parent_id: form.parent_id,
        name: form.name.clone(),
        status: "active".to_string(),
    })
    .await?;

    Ok((StatusCode::CREATED, Json(json!({ "data": topic }))).into_response())
}

#[laravel::query]
pub struct TopicQuery {
    pub bank_id: Option<Uuid>,
    pub q: Option<String>,
    pub per_page: Option<u32>,
    pub page: Option<u32>,
}

pub async fn topics(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<TopicQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
        return Ok(response);
    }

    let mut query = QuestionTopic::query()
        .filter(QuestionTopic::college_id.eq(college_id))
        .order_by(QuestionTopic::name);
    if let Some(bank_id) = filters.bank_id {
        query = query.filter(QuestionTopic::bank_id.eq(bank_id));
    }
    if let Some(q) = filters.q.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let pattern = format!("%{q}%");
        query = query.filter(QuestionTopic::name.like(pattern));
    }

    let topics = query.get().await?;
    let per_page = api_pagination::per_page(filters.per_page, 15, 100);
    let page = api_pagination::page(filters.page);
    let (page_data, meta) = api_pagination::paginate_vec(topics, page, per_page);
    Ok(Json(api_pagination::envelope(json!(page_data), meta)).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateBank {
    #[validate(required, max_length(255))]
    pub name: String,
    pub description: Option<String>,
    pub department_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub status: Option<String>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((college_id, bank_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<UpdateBank>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "questions.create").await? {
        return Ok(response);
    }

    let Some(mut bank) = QuestionBank::query()
        .filter(QuestionBank::id.eq(bank_id))
        .filter(QuestionBank::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Question bank not found.",
        ));
    };

    let status = normalize_status(&form.status).unwrap_or_else(|| bank.status.clone());
    update!(bank {
        name: form.name.clone(),
        description: form.description.clone(),
        department_id: form.department_id,
        course_id: form.course_id,
        status,
    })
    .await?;

    Ok(Json(json!({ "data": bank })).into_response())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((college_id, bank_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "questions.create").await? {
        return Ok(response);
    }

    let Some(_bank) = QuestionBank::query()
        .filter(QuestionBank::id.eq(bank_id))
        .filter(QuestionBank::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Question bank not found.",
        ));
    };

    let question_count = Question::query()
        .filter(Question::bank_id.eq(bank_id))
        .filter(Question::college_id.eq(college_id))
        .get()
        .await?
        .len();
    if question_count > 0 {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "conflict",
            "Cannot delete a bank that still has questions. Move or delete the questions first.",
        ));
    }

    QuestionTopic::query()
        .filter(QuestionTopic::bank_id.eq(bank_id))
        .filter(QuestionTopic::college_id.eq(college_id))
        .delete()
        .await?;

    QuestionBank::query()
        .filter(QuestionBank::id.eq(bank_id))
        .filter(QuestionBank::college_id.eq(college_id))
        .delete()
        .await?;

    Ok(Json(json!({ "data": { "id": bank_id, "deleted": true } })).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateTopic {
    #[validate(required, max_length(255))]
    pub name: String,
    pub bank_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub parent_id: Option<Uuid>,
    pub status: Option<String>,
}

pub async fn update_topic(
    Authenticated(user): Authenticated<User>,
    Params((college_id, topic_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<UpdateTopic>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "questions.create").await? {
        return Ok(response);
    }

    let Some(mut topic) = QuestionTopic::query()
        .filter(QuestionTopic::id.eq(topic_id))
        .filter(QuestionTopic::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Question topic not found.",
        ));
    };

    let status = normalize_status(&form.status).unwrap_or_else(|| topic.status.clone());
    update!(topic {
        name: form.name.clone(),
        bank_id: form.bank_id,
        course_id: form.course_id,
        parent_id: form.parent_id,
        status,
    })
    .await?;

    Ok(Json(json!({ "data": topic })).into_response())
}

pub async fn destroy_topic(
    Authenticated(user): Authenticated<User>,
    Params((college_id, topic_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "questions.create").await? {
        return Ok(response);
    }

    let Some(_topic) = QuestionTopic::query()
        .filter(QuestionTopic::id.eq(topic_id))
        .filter(QuestionTopic::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Question topic not found.",
        ));
    };

    let question_count = Question::query()
        .filter(Question::topic_id.eq(topic_id))
        .filter(Question::college_id.eq(college_id))
        .get()
        .await?
        .len();
    if question_count > 0 {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "conflict",
            "Cannot delete a topic that still has questions. Reassign or delete the questions first.",
        ));
    }

    QuestionTopic::query()
        .filter(QuestionTopic::id.eq(topic_id))
        .filter(QuestionTopic::college_id.eq(college_id))
        .delete()
        .await?;

    Ok(Json(json!({ "data": { "id": topic_id, "deleted": true } })).into_response())
}

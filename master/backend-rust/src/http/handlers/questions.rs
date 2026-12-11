use laravel::auth::Authenticated;
use laravel::http::{Download, Request, UploadedFile};
use laravel::model::update;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

use crate::models::{Course, Question, QuestionBank, QuestionTopic, User};
use crate::support::api_error::json_error;
use crate::support::api_pagination;
use crate::support::csv_util;
use crate::support::question_presenter;
use crate::support::question_service::{self, OptionInput, QuestionInput};
use crate::support::question_types;
use crate::support::rbac;
use crate::support::tenant::college_header_matches;

#[laravel::query]
pub struct QuestionListQuery {
    pub q: Option<String>,
    pub r#type: Option<String>,
    pub status: Option<String>,
    pub bank_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub difficulty: Option<String>,
    pub per_page: Option<u32>,
    pub page: Option<u32>,
}

#[laravel::query]
pub struct QuestionShowQuery {
    pub candidate_safe: Option<String>,
}

async fn can_see_keys(user: &User, college_id: Uuid) -> laravel::Result<bool> {
    if user.is_platform_admin {
        return Ok(true);
    }
    Ok(
        rbac::has_permission_in_college(user, college_id, "questions.create").await?
            || rbac::has_permission_in_college(user, college_id, "questions.review").await?,
    )
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<QuestionListQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
        return Ok(response);
    }

    let mut query = Question::query()
        .filter(Question::college_id.eq(college_id))
        .filter(Question::is_latest.eq(true))
        .with((
            Question::bank,
            Question::course,
            Question::topic,
            Question::tags,
            Question::options,
            Question::answer,
            Question::media,
        ))
        .order_by(Question::created_at.desc());

    if let Some(t) = &filters.r#type {
        query = query.filter(Question::question_type.eq(t.clone()));
    }
    if let Some(status) = &filters.status {
        query = query.filter(Question::status.eq(status.clone()));
    }
    if let Some(bank_id) = filters.bank_id {
        query = query.filter(Question::bank_id.eq(bank_id));
    }
    if let Some(course_id) = filters.course_id {
        query = query.filter(Question::course_id.eq(course_id));
    }
    if let Some(difficulty) = &filters.difficulty {
        query = query.filter(Question::difficulty.eq(difficulty.clone()));
    }
    if let Some(q) = filters.q.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let pattern = format!("%{q}%");
        query = query.filter(
            Question::stem.like(pattern.clone())
                | Question::question_type.like(pattern.clone())
                | Question::status.like(pattern.clone())
                | Question::difficulty.like(pattern),
        );
    }

    let all = query.get().await?;
    let per_page = api_pagination::per_page(filters.per_page, 10, 50);
    let page = api_pagination::page(filters.page);
    let (page_rows, meta) = api_pagination::paginate_vec(all, page, per_page);

    let with_keys = can_see_keys(&user, college_id).await?;
    let data: Vec<Value> = page_rows
        .iter()
        .map(|q| {
            if with_keys {
                question_presenter::admin(q)
            } else {
                question_presenter::candidate_safe(q)
            }
        })
        .collect();

    Ok(Json(api_pagination::envelope(json!(data), meta)).into_response())
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params((college_id, question_id)): Params<(Uuid, Uuid)>,
    Query(filters): Query<QuestionShowQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
        return Ok(response);
    }

    let Some(question) = Question::query()
        .filter(Question::id.eq(question_id))
        .filter(Question::college_id.eq(college_id))
        .with((
            Question::bank,
            Question::course,
            Question::topic,
            Question::tags,
            Question::options,
            Question::answer,
            Question::media,
        ))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Question not found.",
        ));
    };

    let force_safe = matches!(
        filters.candidate_safe.as_deref(),
        Some("1") | Some("true") | Some("yes")
    );
    let with_keys = can_see_keys(&user, college_id).await? && !force_safe;
    let data = if with_keys {
        question_presenter::admin(&question)
    } else {
        question_presenter::candidate_safe(&question)
    };

    Ok(Json(json!({ "data": data })).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreQuestion {
    #[validate(required)]
    pub bank_id: Uuid,
    #[validate(required)]
    pub r#type: String,
    #[validate(required)]
    pub stem: String,
    pub stem_format: Option<String>,
    pub marks: Option<f64>,
    pub difficulty: Option<String>,
    pub explanation: Option<String>,
    pub status: Option<String>,
    pub department_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub topic_id: Option<Uuid>,
    pub options: Option<Vec<StoreOption>>,
    pub answer: Option<Value>,
    pub tags: Option<Vec<String>>,
    pub meta: Option<Value>,
}

#[laravel::input]
#[validate(anyone)]
pub struct StoreOption {
    pub label: Option<String>,
    #[validate(required)]
    pub content: String,
    pub sort_order: Option<i16>,
    pub is_correct: Option<bool>,
}

fn to_input(form: &StoreQuestion) -> Result<QuestionInput, Response> {
    if !question_types::is_valid(&form.r#type) {
        return Err(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "Invalid question type.",
        ));
    }
    let options = form
        .options
        .as_ref()
        .map(|rows| {
            rows.iter()
                .enumerate()
                .map(|(i, o)| OptionInput {
                    label: o.label.clone(),
                    content: o.content.clone(),
                    sort_order: o.sort_order.unwrap_or(i as i16),
                    is_correct: o.is_correct.unwrap_or(false),
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(QuestionInput {
        bank_id: form.bank_id,
        department_id: form.department_id,
        course_id: form.course_id,
        topic_id: form.topic_id,
        question_type: form.r#type.clone(),
        stem: form.stem.clone(),
        stem_format: form
            .stem_format
            .clone()
            .unwrap_or_else(|| "html".to_string()),
        marks: question_service::parse_marks(form.marks),
        difficulty: form
            .difficulty
            .clone()
            .unwrap_or_else(|| "medium".to_string()),
        explanation: form.explanation.clone(),
        status: form.status.clone().unwrap_or_else(|| "draft".to_string()),
        options,
        answer: form.answer.clone(),
        tags: form.tags.clone().unwrap_or_default(),
        meta: form.meta.clone(),
    })
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<StoreQuestion>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "questions.create").await? {
        return Ok(response);
    }

    let Some(bank) = QuestionBank::query()
        .filter(QuestionBank::id.eq(form.bank_id))
        .filter(QuestionBank::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "Bank not found for this college.",
        ));
    };
    let _ = bank;

    let input = match to_input(&form) {
        Ok(input) => input,
        Err(response) => return Ok(response),
    };

    let question = question_service::create_question(college_id, &user, input).await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "data": question_presenter::admin(&question) })),
    )
        .into_response())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((college_id, question_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<StoreQuestion>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "questions.create").await? {
        return Ok(response);
    }

    let Some(question) = Question::query()
        .filter(Question::id.eq(question_id))
        .filter(Question::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Question not found.",
        ));
    };

    let input = match to_input(&form) {
        Ok(input) => input,
        Err(response) => return Ok(response),
    };

    match question_service::update_question(question, &user, input).await? {
        Ok(updated) => Ok(Json(json!({ "data": question_presenter::admin(&updated) })).into_response()),
        Err(message) => Ok(json_error(StatusCode::CONFLICT, "conflict", message)),
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReviewQuestion {
    #[validate(required)]
    pub status: String,
}

pub async fn review(
    Authenticated(user): Authenticated<User>,
    Params((college_id, question_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<ReviewQuestion>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "questions.review").await? {
        return Ok(response);
    }

    let Some(mut question) = Question::query()
        .filter(Question::id.eq(question_id))
        .filter(Question::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Question not found.",
        ));
    };

    if !matches!(
        form.status.as_str(),
        "approved" | "draft" | "in_review" | "retired"
    ) {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "Invalid review status.",
        ));
    }

    update!(question {
        status: form.status.clone(),
        reviewed_by: Some(user.id),
        reviewed_at: Some(laravel::now()),
    })
    .await?;

    let loaded = question_service::load_question(question_id).await?;
    Ok(Json(json!({ "data": question_presenter::admin(&loaded) })).into_response())
}

pub async fn versions(
    Authenticated(user): Authenticated<User>,
    Params((college_id, question_id)): Params<(Uuid, Uuid)>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
        return Ok(response);
    }

    let Some(question) = Question::query()
        .filter(Question::id.eq(question_id))
        .filter(Question::college_id.eq(college_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Question not found.",
        ));
    };

    let root_id = question.root_question_id.unwrap_or(question.id);
    let versions = Question::query()
        .filter(Question::college_id.eq(college_id))
        .filter(Question::root_question_id.eq(root_id) | Question::id.eq(root_id))
        .with((
            Question::bank,
            Question::course,
            Question::topic,
            Question::tags,
            Question::options,
            Question::answer,
            Question::media,
        ))
        .order_by(Question::version.desc())
        .get()
        .await?;

    let with_keys = can_see_keys(&user, college_id).await?;
    let data: Vec<Value> = versions
        .iter()
        .map(|q| {
            if with_keys {
                question_presenter::admin(q)
            } else {
                question_presenter::candidate_safe(q)
            }
        })
        .collect();

    Ok(Json(json!({ "data": data })).into_response())
}

#[laravel::query]
pub struct QuestionExportQuery {
    pub bank_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub status: Option<String>,
    pub r#type: Option<String>,
}

pub async fn export(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<QuestionExportQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "questions.create").await? {
        return Ok(response);
    }

    let mut query = Question::query()
        .filter(Question::college_id.eq(college_id))
        .filter(Question::is_latest.eq(true))
        .with((
            Question::bank,
            Question::course,
            Question::topic,
            Question::tags,
            Question::options,
            Question::answer,
        ))
        .order_by(Question::created_at.desc());

    if let Some(bank_id) = filters.bank_id {
        query = query.filter(Question::bank_id.eq(bank_id));
    }
    if let Some(course_id) = filters.course_id {
        query = query.filter(Question::course_id.eq(course_id));
    }
    if let Some(status) = &filters.status {
        query = query.filter(Question::status.eq(status.clone()));
    }
    if let Some(t) = &filters.r#type {
        query = query.filter(Question::question_type.eq(t.clone()));
    }

    let questions = query.get().await?;
    let header: Vec<String> = csv_util::question_headers()
        .into_iter()
        .map(str::to_string)
        .collect();
    let mut lines = vec![csv_util::join_row(&header)];

    for question in questions {
        let mut option_cells = vec![String::new(); 6];
        let mut correct_labels = Vec::new();
        for option in question.options.iter() {
            let label = option
                .label
                .clone()
                .unwrap_or_else(|| "?".into())
                .to_ascii_uppercase();
            if let Some(index) = (b'A'..=b'F').position(|c| label.as_bytes().first() == Some(&c)) {
                if index < option_cells.len() {
                    option_cells[index] = option.content.clone();
                }
            }
            if option.is_correct {
                correct_labels.push(label);
            }
        }

        let answer = match &*question.answer {
            Some(a) => (*a.payload).clone(),
            None => Value::Null,
        };

        let accepted = answer
            .get("accepted")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str())
                    .collect::<Vec<_>>()
                    .join(" | ")
            })
            .unwrap_or_default();

        let match_pairs = answer
            .get("pairs")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|pair| {
                        let left = pair.get("left")?.as_str()?;
                        let right = pair.get("right")?.as_str()?;
                        Some(format!("{left}={right}"))
                    })
                    .collect::<Vec<_>>()
                    .join(" | ")
            })
            .unwrap_or_default();

        let order_items = answer
            .get("order")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str())
                    .collect::<Vec<_>>()
                    .join(" | ")
            })
            .unwrap_or_default();

        let essay_min = answer
            .get("min_words")
            .and_then(|v| v.as_i64())
            .map(|n| n.to_string())
            .unwrap_or_default();
        let essay_max = answer
            .get("max_words")
            .and_then(|v| v.as_i64())
            .map(|n| n.to_string())
            .unwrap_or_default();
        let essay_notes = answer
            .get("notes")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let tags = question
            .tags
            .iter()
            .map(|t| t.name.clone())
            .collect::<Vec<_>>()
            .join("|");

        let topic_name = match &*question.topic {
            Some(t) => t.name.clone(),
            None => String::new(),
        };
        let course_code = match &*question.course {
            Some(c) => c.code.clone(),
            None => String::new(),
        };

        let row = vec![
            question.question_type.clone(),
            question.stem.clone(),
            question.marks.to_string(),
            question.difficulty.clone(),
            question.status.clone(),
            question.bank.name.clone(),
            topic_name,
            course_code,
            tags,
            question.explanation.clone().unwrap_or_default(),
            option_cells[0].clone(),
            option_cells[1].clone(),
            option_cells[2].clone(),
            option_cells[3].clone(),
            option_cells[4].clone(),
            option_cells[5].clone(),
            correct_labels.join(";"),
            accepted,
            match_pairs,
            order_items,
            essay_min,
            essay_max,
            essay_notes,
        ];
        lines.push(csv_util::join_row(&row));
    }

    let csv = format!("{}\n", lines.join("\n"));
    Ok(Download::new(format!("questions-{college_id}.csv"), csv).into_response())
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

    let header: Vec<String> = csv_util::question_headers()
        .into_iter()
        .map(str::to_string)
        .collect();
    let mut lines = vec![csv_util::join_row(&header)];
    for sample in csv_util::question_template_rows() {
        let row: Vec<String> = sample.into_iter().map(str::to_string).collect();
        lines.push(csv_util::join_row(&row));
    }
    let csv = format!("{}\n", lines.join("\n"));
    Ok(Download::new("question-import-template.csv", csv).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct ImportQuestions {
    #[validate(required)]
    pub file: UploadedFile,
    pub bank_id: Option<Uuid>,
}

pub async fn import(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<ImportQuestions>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "questions.create").await? {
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

    let default_bank_id = form.bank_id;

    let mut created = 0u32;
    let mut skipped = Vec::new();

    for row in rows {
        let Some(qtype) = csv_util::get(&row, &["type", "question_type"]).map(|s| s.to_string())
        else {
            skipped.push(json!({
                "row": row.get("__row").cloned().unwrap_or_default(),
                "reason": "missing type",
            }));
            continue;
        };
        if !question_types::is_valid(&qtype) {
            skipped.push(json!({
                "row": row.get("__row").cloned().unwrap_or_default(),
                "reason": format!("invalid type: {qtype}"),
            }));
            continue;
        }

        let Some(stem) = csv_util::get(&row, &["stem", "question", "prompt"]).map(|s| s.to_string())
        else {
            skipped.push(json!({
                "row": row.get("__row").cloned().unwrap_or_default(),
                "reason": "missing stem",
            }));
            continue;
        };

        let bank = if let Some(name) = csv_util::get(&row, &["bank", "bank_name"]) {
            QuestionBank::query()
                .filter(QuestionBank::college_id.eq(college_id))
                .filter(QuestionBank::name.eq(name.to_string()))
                .first()
                .await?
        } else if let Some(bank_id) = default_bank_id {
            QuestionBank::query()
                .filter(QuestionBank::id.eq(bank_id))
                .filter(QuestionBank::college_id.eq(college_id))
                .first()
                .await?
        } else {
            None
        };

        let Some(bank) = bank else {
            skipped.push(json!({
                "row": row.get("__row").cloned().unwrap_or_default(),
                "reason": "bank not found (provide bank name or default bank)",
            }));
            continue;
        };

        let topic_id = if let Some(name) = csv_util::get(&row, &["topic", "topic_name"]) {
            let mut topic_q = QuestionTopic::query()
                .filter(QuestionTopic::college_id.eq(college_id))
                .filter(QuestionTopic::name.eq(name.to_string()));
            topic_q = topic_q.filter(QuestionTopic::bank_id.eq(bank.id));
            let found = topic_q.first().await?;
            // Fall back to college-wide name match for older CSVs.
            if found.is_some() {
                found.map(|t| t.id)
            } else {
                QuestionTopic::query()
                    .filter(QuestionTopic::college_id.eq(college_id))
                    .filter(QuestionTopic::name.eq(name.to_string()))
                    .first()
                    .await?
                    .map(|t| t.id)
            }
        } else {
            None
        };

        let course_id = if let Some(code) = csv_util::get(&row, &["course_code", "course"]) {
            Course::query()
                .filter(Course::college_id.eq(college_id))
                .filter(Course::code.eq(code.to_string()))
                .first()
                .await?
                .map(|c| c.id)
        } else {
            bank.course_id
        };

        let marks = csv_util::get(&row, &["marks"])
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(1.0);
        let difficulty = csv_util::get(&row, &["difficulty"])
            .unwrap_or("medium")
            .to_string();
        let status = csv_util::get(&row, &["status"])
            .unwrap_or("draft")
            .to_string();
        let explanation = csv_util::get(&row, &["explanation"]).map(|s| s.to_string());
        let tags = csv_util::get(&row, &["tags"])
            .map(|s| {
                s.split(|c| c == '|' || c == ',' || c == ';')
                    .map(|part| part.trim().to_string())
                    .filter(|part| !part.is_empty())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        let correct_raw = csv_util::get(&row, &["correct"]).unwrap_or("").to_ascii_uppercase();
        let correct_set: std::collections::HashSet<char> = correct_raw
            .chars()
            .filter(|c| c.is_ascii_alphabetic())
            .collect();

        let mut options = Vec::new();
        for (index, key) in [
            "option_a", "option_b", "option_c", "option_d", "option_e", "option_f",
        ]
        .into_iter()
        .enumerate()
        {
            if let Some(content) = csv_util::get(&row, &[key]) {
                let label = char::from_u32(('A' as u32) + index as u32).unwrap_or('A');
                options.push(OptionInput {
                    label: Some(label.to_string()),
                    content: content.to_string(),
                    sort_order: index as i16,
                    is_correct: correct_set.contains(&label),
                });
            }
        }

        if qtype == "true_false" && options.is_empty() {
            let truth = correct_raw.contains('T') || correct_raw.contains("TRUE");
            options = vec![
                OptionInput {
                    label: Some("A".into()),
                    content: "True".into(),
                    sort_order: 0,
                    is_correct: truth || correct_set.contains(&'A'),
                },
                OptionInput {
                    label: Some("B".into()),
                    content: "False".into(),
                    sort_order: 1,
                    is_correct: (!truth && !correct_set.is_empty()) || correct_set.contains(&'B'),
                },
            ];
        }

        let answer = if question_types::uses_answer_payload(&qtype) {
            match qtype.as_str() {
                "fill_blank" | "short_answer" => {
                    let accepted = csv_util::get(&row, &["accepted_answers", "answers"])
                        .unwrap_or("")
                        .split('|')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>();
                    Some(json!({ "accepted": accepted, "case_sensitive": false }))
                }
                "essay" => Some(json!({
                    "min_words": csv_util::get(&row, &["essay_min_words"]).and_then(|s| s.parse::<i64>().ok()),
                    "max_words": csv_util::get(&row, &["essay_max_words"]).and_then(|s| s.parse::<i64>().ok()),
                    "notes": csv_util::get(&row, &["essay_notes"]).unwrap_or(""),
                })),
                "matching" => {
                    let pairs = csv_util::get(&row, &["match_pairs", "pairs"])
                        .unwrap_or("")
                        .split('|')
                        .filter_map(|part| {
                            let (left, right) = part.split_once('=')?;
                            Some(json!({
                                "left": left.trim(),
                                "right": right.trim(),
                            }))
                        })
                        .collect::<Vec<_>>();
                    Some(json!({ "pairs": pairs }))
                }
                "ordering" => {
                    let order = csv_util::get(&row, &["order_items", "order"])
                        .unwrap_or("")
                        .split('|')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>();
                    Some(json!({ "order": order }))
                }
                _ => None,
            }
        } else {
            None
        };

        let input = QuestionInput {
            bank_id: bank.id,
            department_id: bank.department_id,
            course_id,
            topic_id,
            question_type: qtype,
            stem,
            stem_format: "html".into(),
            marks: question_service::parse_marks(Some(marks)),
            difficulty,
            explanation,
            status,
            options,
            answer,
            tags,
            meta: None,
        };

        question_service::create_question(college_id, &user, input).await?;
        created += 1;
    }

    Ok(Json(json!({
        "data": {
            "created": created,
            "skipped": skipped,
        }
    }))
    .into_response())
}

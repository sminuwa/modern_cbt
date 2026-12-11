use laravel::db::Json;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{
    Examination, ExaminationItem, ExaminationPackage, ExaminationPool, ExaminationSection,
    ExaminationWorkflowEvent, Question, Registration, User,
};
use crate::support::centre_service;
use crate::support::examination_presenter;
use crate::support::package_signer;
use crate::support::question_presenter;
use crate::support::{examination_presenter as presenter};

pub async fn load_exam_graph(
    exam_id: Uuid,
) -> laravel::Result<(
    Examination,
    Vec<ExaminationSection>,
    Vec<ExaminationItem>,
    Vec<ExaminationPool>,
)> {
    let exam = Examination::query()
        .filter(Examination::id.eq(exam_id))
        .first()
        .await?
        .expect("exam exists");
    let sections = ExaminationSection::query()
        .filter(ExaminationSection::examination_id.eq(exam_id))
        .order_by(ExaminationSection::sort_order)
        .get()
        .await?;
    let items = ExaminationItem::query()
        .filter(ExaminationItem::examination_id.eq(exam_id))
        .with(ExaminationItem::question.with((
            Question::bank,
            Question::course,
            Question::topic,
            Question::options,
            Question::answer,
            Question::media,
            Question::tags,
        )))
        .order_by(ExaminationItem::sort_order)
        .get()
        .await?;
    let pools = ExaminationPool::query()
        .filter(ExaminationPool::examination_id.eq(exam_id))
        .with((ExaminationPool::bank, ExaminationPool::topic))
        .order_by(ExaminationPool::sort_order)
        .get()
        .await?;
    Ok((exam, sections, items, pools))
}

pub fn normalize_purpose(raw: Option<&str>) -> String {
    match raw.map(|s| s.trim().to_lowercase()).as_deref() {
        Some("professional") => "professional".to_string(),
        Some("promotional") => "promotional".to_string(),
        Some("other") => "other".to_string(),
        _ => "academic".to_string(),
    }
}

pub fn purpose_is_academic(purpose: &str) -> bool {
    purpose == "academic"
}

pub async fn create_exam(
    college_id: Uuid,
    actor: &User,
    title: String,
    purpose: Option<String>,
    duration_minutes: i32,
    shuffle_questions: bool,
    shuffle_options: bool,
    assigned_centres: Option<Value>,
    course_id: Option<Uuid>,
    department_id: Option<Uuid>,
    session_id: Option<Uuid>,
    semester_id: Option<Uuid>,
    instructions: Option<String>,
    attempt_limit: i16,
) -> laravel::Result<Value> {
    let id = laravel::str::uuid7();
    let purpose = normalize_purpose(purpose.as_deref());
    let (session_id, semester_id) = if purpose_is_academic(&purpose) {
        (session_id, semester_id)
    } else {
        (None, None)
    };
    let eligibility = json!({
        "use_registration": true,
        "use_course_registration": purpose_is_academic(&purpose),
        "mode": if purpose_is_academic(&purpose) { "course" } else { "open" },
        "programme_ids": [],
        "level_ids": [],
    });
    // V1: exams always run at the college home centre when none are supplied.
    let assigned_centres = if centre_service::assigned_centres_missing(&assigned_centres) {
        match centre_service::home_centre_assignment(college_id).await? {
            Some(home) => Some(json!([home])),
            None => assigned_centres,
        }
    } else {
        assigned_centres
    };
    create!(Examination {
        id,
        college_id,
        course_id,
        department_id,
        session_id,
        semester_id,
        title,
        purpose,
        description: None::<String>,
        instructions,
        duration_minutes,
        starts_at: None::<laravel::time::Timestamp>,
        ends_at: None::<laravel::time::Timestamp>,
        total_marks: "0.00".parse::<Decimal>().unwrap(),
        negative_marking: false,
        negative_mark_value: "0.00".parse::<Decimal>().unwrap(),
        attempt_limit,
        shuffle_questions,
        shuffle_options,
        status: "draft".to_string(),
        return_reason: None::<String>,
        review_notes: None::<String>,
        created_by: Some(actor.id),
        updated_by: Some(actor.id),
        reviewed_by: None::<i64>,
        reviewed_at: None::<laravel::time::Timestamp>,
        approved_by: None::<i64>,
        approved_at: None::<laravel::time::Timestamp>,
        published_by: None::<i64>,
        published_at: None::<laravel::time::Timestamp>,
        published_version: None::<String>,
        content_sha256: None::<String>,
        eligibility: Some(Json(eligibility)),
        assigned_centres: assigned_centres.map(Json),
        meta: None::<Json<Value>>,
    })
    .await?;

    create!(ExaminationSection {
        id: laravel::str::uuid7(),
        examination_id: id,
        title: "Section A".to_string(),
        instructions: None::<String>,
        sort_order: 0i16,
        marks: None::<Decimal>,
        shuffle_questions: false,
        shuffle_options: false,
    })
    .await?;

    let (exam, sections, items, pools) = load_exam_graph(id).await?;
    Ok(presenter::admin(&exam, &sections, &items, &pools))
}

pub struct ExamSettingsUpdate {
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
    pub negative_mark_value: Option<Decimal>,
    pub attempt_limit: Option<i16>,
    pub shuffle_questions: Option<bool>,
    pub shuffle_options: Option<bool>,
    /// ISO-8601 / datetime-local strings; empty string clears.
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
    pub assigned_centres: Option<Value>,
}

fn parse_optional_timestamp(raw: Option<String>) -> Result<Option<laravel::time::Timestamp>, &'static str> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    // datetime-local (no offset) → treat as UTC wall time for storage.
    let normalized = if trimmed.len() == 16 && trimmed.chars().nth(10) == Some('T') {
        format!("{trimmed}:00Z")
    } else if trimmed.len() == 19 && trimmed.chars().nth(10) == Some('T') && !trimmed.ends_with('Z') && !trimmed.contains('+') {
        format!("{trimmed}Z")
    } else {
        trimmed.to_string()
    };
    normalized
        .parse::<laravel::time::Timestamp>()
        .map(Some)
        .map_err(|_| "Invalid examination date/time.")
}

pub async fn update_exam(
    mut exam: Examination,
    actor: &User,
    patch: ExamSettingsUpdate,
) -> laravel::Result<Result<Value, &'static str>> {
    if !exam.is_editable() {
        return Ok(Err(
            "This examination is locked for editing in its current status.",
        ));
    }

    let title = patch
        .title
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| exam.title.clone());
    let duration_minutes = patch.duration_minutes.unwrap_or(exam.duration_minutes);
    let attempt_limit = patch.attempt_limit.unwrap_or(exam.attempt_limit);
    let shuffle_questions = patch.shuffle_questions.unwrap_or(exam.shuffle_questions);
    let shuffle_options = patch.shuffle_options.unwrap_or(exam.shuffle_options);
    let negative_marking = patch.negative_marking.unwrap_or(exam.negative_marking);
    let negative_mark_value = patch
        .negative_mark_value
        .unwrap_or_else(|| exam.negative_mark_value.clone());
    let description = patch.description.and_then(|s| {
        let t = s.trim().to_string();
        if t.is_empty() {
            None
        } else {
            Some(t)
        }
    });
    let instructions = patch.instructions.and_then(|s| {
        let t = s.trim().to_string();
        if t.is_empty() {
            None
        } else {
            Some(t)
        }
    });
    let purpose = patch
        .purpose
        .as_deref()
        .map(|s| normalize_purpose(Some(s)))
        .unwrap_or_else(|| normalize_purpose(Some(&exam.purpose)));
    // Absolute academic links from the configure form (null clears).
    let course_id = patch.course_id;
    let department_id = patch.department_id;
    let (session_id, semester_id) = if purpose_is_academic(&purpose) {
        (patch.session_id, patch.semester_id)
    } else {
        (None, None)
    };
    let assigned_centres = match patch.assigned_centres {
        Some(value) if centre_service::assigned_centres_missing(&Some(value.clone())) => {
            match centre_service::home_centre_assignment(exam.college_id).await? {
                Some(home) => Some(Json(json!([home]))),
                None => Some(Json(value)),
            }
        }
        Some(value) => Some(Json(value)),
        None => {
            let existing = exam.assigned_centres.clone();
            let missing = existing
                .as_ref()
                .map(|j| (**j).clone())
                .map(|v| centre_service::assigned_centres_missing(&Some(v)))
                .unwrap_or(true);
            if missing {
                match centre_service::home_centre_assignment(exam.college_id).await? {
                    Some(home) => Some(Json(json!([home]))),
                    None => existing,
                }
            } else {
                existing
            }
        }
    };

    let starts_at = match parse_optional_timestamp(patch.starts_at) {
        Ok(v) => v,
        Err(message) => return Ok(Err(message)),
    };
    let ends_at = match parse_optional_timestamp(patch.ends_at) {
        Ok(v) => v,
        Err(message) => return Ok(Err(message)),
    };
    if let (Some(start), Some(end)) = (&starts_at, &ends_at) {
        if end < start {
            return Ok(Err("End date/time must be on or after the start."));
        }
    }

    update!(exam {
        title,
        purpose,
        description,
        instructions,
        course_id,
        department_id,
        session_id,
        semester_id,
        duration_minutes,
        negative_marking,
        negative_mark_value,
        attempt_limit,
        shuffle_questions,
        shuffle_options,
        starts_at,
        ends_at,
        assigned_centres,
        updated_by: Some(actor.id),
    })
    .await?;

    let (exam, sections, items, pools) = load_exam_graph(exam.id).await?;
    Ok(Ok(presenter::admin(&exam, &sections, &items, &pools)))
}

pub async fn recompute_total_marks(exam_id: Uuid) -> laravel::Result<()> {
    let (mut exam, _, items, pools) = load_exam_graph(exam_id).await?;
    let item_marks: f64 = items
        .iter()
        .map(|i| {
            examination_presenter::effective_marks(i)
                .to_string()
                .parse::<f64>()
                .unwrap_or(0.0)
        })
        .sum();
    let pool_marks: f64 = pools
        .iter()
        .map(|p| {
            let each = p
                .marks_each
                .as_ref()
                .map(|d| d.to_string().parse::<f64>().unwrap_or(1.0))
                .unwrap_or(1.0);
            each * f64::from(p.pick_count)
        })
        .sum();
    let total = format!("{:.2}", item_marks + pool_marks)
        .parse::<Decimal>()
        .unwrap();
    update!(exam { total_marks: total }).await?;
    Ok(())
}

pub async fn add_items(
    exam: Examination,
    rows: Vec<(Uuid, Option<Uuid>, Option<Decimal>)>,
) -> laravel::Result<Result<Value, &'static str>> {
    if !exam.is_editable() {
        return Ok(Err(
            "This examination is locked for editing in its current status.",
        ));
    }
    let default_section = ExaminationSection::query()
        .filter(ExaminationSection::examination_id.eq(exam.id))
        .order_by(ExaminationSection::sort_order)
        .first()
        .await?;

    let existing = ExaminationItem::query()
        .filter(ExaminationItem::examination_id.eq(exam.id))
        .get()
        .await?;
    let mut order = existing
        .iter()
        .map(|i| i.sort_order)
        .max()
        .unwrap_or(0);

    for (question_id, section_id, marks) in rows {
        let Some(question) = Question::query()
            .filter(Question::id.eq(question_id))
            .filter(Question::college_id.eq(exam.college_id))
            .first()
            .await?
        else {
            continue;
        };
        if question.status == "retired" {
            continue;
        }
        let already = existing.iter().any(|i| i.question_id == question_id);
        if already {
            continue;
        }
        order += 1;
        let section = section_id.or_else(|| default_section.as_ref().map(|s| s.id));
        let marks = marks.unwrap_or_else(|| question.marks.clone());
        create!(ExaminationItem {
            id: laravel::str::uuid7(),
            examination_id: exam.id,
            section_id: section,
            question_id,
            sort_order: order,
            marks: Some(marks),
        })
        .await?;
    }

    recompute_total_marks(exam.id).await?;
    let (exam, sections, items, pools) = load_exam_graph(exam.id).await?;
    Ok(Ok(presenter::admin(&exam, &sections, &items, &pools)))
}

pub async fn add_pool(
    exam: Examination,
    section_id: Option<Uuid>,
    bank_id: Option<Uuid>,
    topic_id: Option<Uuid>,
    difficulty: Option<String>,
    pick_count: i16,
    marks_each: Option<Decimal>,
    title: Option<String>,
) -> laravel::Result<Result<Value, &'static str>> {
    if !exam.is_editable() {
        return Ok(Err(
            "This examination is locked for editing in its current status.",
        ));
    }
    let section = match section_id {
        Some(id) => Some(id),
        None => ExaminationSection::query()
            .filter(ExaminationSection::examination_id.eq(exam.id))
            .order_by(ExaminationSection::sort_order)
            .first()
            .await?
            .map(|s| s.id),
    };
    let order = ExaminationPool::query()
        .filter(ExaminationPool::examination_id.eq(exam.id))
        .get()
        .await?
        .iter()
        .map(|p| p.sort_order)
        .max()
        .unwrap_or(-1)
        + 1;

    create!(ExaminationPool {
        id: laravel::str::uuid7(),
        examination_id: exam.id,
        section_id: section,
        bank_id,
        topic_id,
        difficulty,
        pick_count,
        marks_each,
        title,
        filters: None::<Json<Value>>,
        sort_order: order,
    })
    .await?;
    recompute_total_marks(exam.id).await?;
    let (exam, sections, items, pools) = load_exam_graph(exam.id).await?;
    Ok(Ok(presenter::admin(&exam, &sections, &items, &pools)))
}

pub async fn remove_item(
    exam: Examination,
    item_id: Uuid,
) -> laravel::Result<Result<Value, &'static str>> {
    if !exam.is_editable() {
        return Ok(Err(
            "This examination is locked for editing in its current status.",
        ));
    }
    let Some(_item) = ExaminationItem::query()
        .filter(ExaminationItem::id.eq(item_id))
        .filter(ExaminationItem::examination_id.eq(exam.id))
        .first()
        .await?
    else {
        return Ok(Err("Examination item not found."));
    };

    ExaminationItem::query()
        .filter(ExaminationItem::id.eq(item_id))
        .filter(ExaminationItem::examination_id.eq(exam.id))
        .delete()
        .await?;

    recompute_total_marks(exam.id).await?;
    let (exam, sections, items, pools) = load_exam_graph(exam.id).await?;
    Ok(Ok(presenter::admin(&exam, &sections, &items, &pools)))
}

pub async fn remove_pool(
    exam: Examination,
    pool_id: Uuid,
) -> laravel::Result<Result<Value, &'static str>> {
    if !exam.is_editable() {
        return Ok(Err(
            "This examination is locked for editing in its current status.",
        ));
    }
    let Some(_pool) = ExaminationPool::query()
        .filter(ExaminationPool::id.eq(pool_id))
        .filter(ExaminationPool::examination_id.eq(exam.id))
        .first()
        .await?
    else {
        return Ok(Err("Examination pool not found."));
    };

    ExaminationPool::query()
        .filter(ExaminationPool::id.eq(pool_id))
        .filter(ExaminationPool::examination_id.eq(exam.id))
        .delete()
        .await?;

    recompute_total_marks(exam.id).await?;
    let (exam, sections, items, pools) = load_exam_graph(exam.id).await?;
    Ok(Ok(presenter::admin(&exam, &sections, &items, &pools)))
}

pub async fn submit(mut exam: Examination, actor: &User) -> laravel::Result<Result<Value, String>> {
    if !exam.is_editable() {
        return Ok(Err(
            "This examination is locked for editing in its current status.".into(),
        ));
    }
    let (exam_loaded, _sections, items, pools) = load_exam_graph(exam.id).await?;
    let validation = presenter::validation(&exam_loaded, &items, &pools);
    if validation["ok"] != true {
        let errors = validation["errors"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default();
        return Ok(Err(errors));
    }

    for item in &items {
        if let Some(mut q) = Question::query()
            .filter(Question::id.eq(item.question_id))
            .first()
            .await?
        {
            update!(q { is_locked: true }).await?;
        }
    }

    let from = exam.status.clone();
    update!(exam {
        status: "submitted".to_string(),
        updated_by: Some(actor.id),
        return_reason: None::<String>,
    })
    .await?;
    record_event(
        exam.college_id,
        exam.id,
        actor,
        "submit",
        Some(from),
        "submitted",
        None,
        None,
    )
    .await?;

    let (exam, sections, items, pools) = load_exam_graph(exam.id).await?;
    let _ = sections;
    Ok(Ok(presenter::admin(&exam, &sections, &items, &pools)))
}

pub async fn start_review(
    mut exam: Examination,
    actor: &User,
) -> laravel::Result<Result<Value, &'static str>> {
    if !matches!(exam.status.as_str(), "submitted" | "in_review") {
        return Ok(Err("Only submitted examinations can enter review."));
    }
    let from = exam.status.clone();
    update!(exam {
        status: "in_review".to_string(),
        reviewed_by: Some(actor.id),
        reviewed_at: Some(laravel::now()),
        updated_by: Some(actor.id),
        return_reason: None::<String>,
    })
    .await?;
    record_event(
        exam.college_id,
        exam.id,
        actor,
        "start_review",
        Some(from),
        "in_review",
        None,
        None,
    )
    .await?;
    let (exam, sections, items, pools) = load_exam_graph(exam.id).await?;
    Ok(Ok(presenter::admin(&exam, &sections, &items, &pools)))
}

pub async fn return_exam(
    mut exam: Examination,
    actor: &User,
    reason: String,
) -> laravel::Result<Result<Value, &'static str>> {
    if !matches!(
        exam.status.as_str(),
        "submitted" | "in_review" | "approved"
    ) {
        return Ok(Err(
            "This examination cannot be returned in its current status.",
        ));
    }
    if reason.trim().is_empty() {
        return Ok(Err("A return reason is required."));
    }
    let from = exam.status.clone();
    update!(exam {
        status: "returned".to_string(),
        return_reason: Some(reason.clone()),
        review_notes: Some(reason.clone()),
        reviewed_by: Some(actor.id),
        reviewed_at: Some(laravel::now()),
        updated_by: Some(actor.id),
        approved_by: None::<i64>,
        approved_at: None::<laravel::time::Timestamp>,
    })
    .await?;
    record_event(
        exam.college_id,
        exam.id,
        actor,
        "return",
        Some(from),
        "returned",
        Some(reason),
        None,
    )
    .await?;
    let (exam, sections, items, pools) = load_exam_graph(exam.id).await?;
    Ok(Ok(presenter::admin(&exam, &sections, &items, &pools)))
}

pub async fn approve(
    mut exam: Examination,
    actor: &User,
    notes: Option<String>,
) -> laravel::Result<Result<Value, String>> {
    if !matches!(exam.status.as_str(), "submitted" | "in_review") {
        return Ok(Err(
            "Only submitted/in-review examinations can be approved.".into(),
        ));
    }
    let (_, _, items, pools) = load_exam_graph(exam.id).await?;
    let validation = presenter::validation(&exam, &items, &pools);
    if validation["ok"] != true {
        let errors = validation["errors"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default();
        return Ok(Err(errors));
    }
    let from = exam.status.clone();
    let reviewed_by = exam.reviewed_by.unwrap_or(actor.id);
    update!(exam {
        status: "approved".to_string(),
        approved_by: Some(actor.id),
        approved_at: Some(laravel::now()),
        reviewed_by: Some(reviewed_by),
        reviewed_at: Some(laravel::now()),
        review_notes: notes.clone(),
        return_reason: None::<String>,
        updated_by: Some(actor.id),
    })
    .await?;
    record_event(
        exam.college_id,
        exam.id,
        actor,
        "approve",
        Some(from),
        "approved",
        notes,
        None,
    )
    .await?;
    let (exam, sections, items, pools) = load_exam_graph(exam.id).await?;
    Ok(Ok(presenter::admin(&exam, &sections, &items, &pools)))
}

pub fn workflow_mode(college_settings: &Option<Json<Value>>) -> String {
    college_settings
        .as_ref()
        .and_then(|s| s.get("exam_workflow"))
        .and_then(|w| w.get("mode"))
        .and_then(|m| m.as_str())
        .unwrap_or("approval")
        .to_string()
}

pub fn requires_departmental_review(college_settings: &Option<Json<Value>>) -> bool {
    workflow_mode(college_settings) == "departmental"
}

pub async fn publish(
    mut exam: Examination,
    actor: &User,
    college_settings: &Option<Json<Value>>,
    force_direct: bool,
) -> laravel::Result<Result<(Value, crate::models::ExaminationPackage), String>> {
    let mode = workflow_mode(college_settings);
    let from = exam.status.clone();

    if force_direct || mode == "direct" {
        if !matches!(
            exam.status.as_str(),
            "draft" | "submitted" | "in_review" | "approved"
        ) {
            return Ok(Err(
                "Examination cannot be published from its current status.".into(),
            ));
        }
        if exam.status == "draft" {
            let exam_id = exam.id;
            match Box::pin(submit(exam, actor)).await? {
                Ok(_) => {}
                Err(e) => return Ok(Err(e)),
            }
            exam = Examination::query()
                .filter(Examination::id.eq(exam_id))
                .first()
                .await?
                .expect("exam");
        }
    } else if exam.status != "approved" {
        return Ok(Err(
            "Approval is required before publishing under the college workflow.".into(),
        ));
    }

    let (exam_loaded, sections, items, pools) = load_exam_graph(exam.id).await?;
    let mut payload = presenter::preview(&exam_loaded, &sections, &items, &pools);
    if let Some(obj) = payload.as_object_mut() {
        obj.insert(
            "assigned_centres".into(),
            exam_loaded
                .assigned_centres
                .as_ref()
                .map(|j| (**j).clone())
                .unwrap_or(json!([])),
        );
    }
    // Embed candidate-safe bank snapshots so centres can materialise pool picks offline.
    attach_pool_source_questions(&mut payload, exam_loaded.college_id).await?;
    let canonical = package_signer::canonical_json(&payload);
    let sha = package_signer::content_sha256(&canonical);

    let pkg_count = crate::models::ExaminationPackage::query()
        .filter(crate::models::ExaminationPackage::examination_id.eq(exam.id))
        .get()
        .await?
        .len();
    let version = format!("1.{pkg_count}.0");
    let package_id = laravel::str::uuid7();
    let item_count = payload["validation"]["fixed_items"].as_u64().unwrap_or(0) as i32
        + payload["validation"]["pool_picks"].as_u64().unwrap_or(0) as i32;

    let centre_ids: Vec<Value> = exam_loaded
        .assigned_centres
        .as_ref()
        .and_then(|j| j.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|c| c.get("id").cloned())
                .collect()
        })
        .unwrap_or_default();

    let manifest = json!({
        "package_id": package_id,
        "examination_id": exam.id,
        "college_id": exam.college_id,
        "version": version,
        "title": exam.title,
        "content_sha256": sha,
        "created_at": laravel::now().to_string(),
        "candidate_safe": true,
        "assigned_centre_ids": centre_ids,
        "item_count": item_count,
        "duration_minutes": exam.duration_minutes,
    });
    let signature = package_signer::sign(&package_id.to_string(), &version, &sha);

    let package = create!(crate::models::ExaminationPackage {
        id: package_id,
        college_id: exam.college_id,
        examination_id: exam.id,
        version: version.clone(),
        status: "ready".to_string(),
        title: exam.title.clone(),
        duration_minutes: exam.duration_minutes,
        item_count,
        candidate_safe: true,
        content_sha256: sha.clone(),
        manifest: Json(manifest),
        signature: Json(signature),
        payload: Json(payload),
        assigned_centres: exam_loaded.assigned_centres.clone(),
        created_by: Some(actor.id),
        distributed_at: None::<laravel::time::Timestamp>,
    })
    .await?;

    update!(exam {
        status: "published".to_string(),
        published_by: Some(actor.id),
        published_at: Some(laravel::now()),
        published_version: Some(version.clone()),
        content_sha256: Some(sha),
        updated_by: Some(actor.id),
        return_reason: None::<String>,
    })
    .await?;

    record_event(
        exam.college_id,
        exam.id,
        actor,
        "publish",
        Some(from),
        "published",
        None,
        Some(json!({ "package_id": package.id, "version": version })),
    )
    .await?;

    let (exam, sections, items, pools) = load_exam_graph(exam.id).await?;
    Ok(Ok((
        presenter::admin(&exam, &sections, &items, &pools),
        package,
    )))
}

/// Withdraw centre-facing packages and return the exam to draft for re-edit / re-publish.
pub async fn unpublish(
    mut exam: Examination,
    actor: &User,
) -> laravel::Result<Result<Value, String>> {
    if exam.status != "published" {
        return Ok(Err(
            "Only published examinations can be unpublished.".into(),
        ));
    }

    let from = exam.status.clone();
    let packages = ExaminationPackage::query()
        .filter(ExaminationPackage::examination_id.eq(exam.id))
        .get()
        .await?;

    let mut withdrawn = 0usize;
    for mut pkg in packages {
        if pkg.status == "withdrawn" {
            continue;
        }
        update!(pkg {
            status: "withdrawn".to_string(),
        })
        .await?;
        withdrawn += 1;
    }

    update!(exam {
        status: "draft".to_string(),
        published_by: None::<i64>,
        published_at: None::<laravel::time::Timestamp>,
        published_version: None::<String>,
        updated_by: Some(actor.id),
    })
    .await?;

    record_event(
        exam.college_id,
        exam.id,
        actor,
        "unpublish",
        Some(from),
        "draft",
        None,
        Some(json!({ "packages_withdrawn": withdrawn })),
    )
    .await?;

    let (exam, sections, items, pools) = load_exam_graph(exam.id).await?;
    Ok(Ok(presenter::admin(&exam, &sections, &items, &pools)))
}

pub async fn delete_exam(exam: Examination) -> laravel::Result<Result<(), &'static str>> {
    let packages = ExaminationPackage::query()
        .filter(ExaminationPackage::examination_id.eq(exam.id))
        .get()
        .await?;
    if packages
        .iter()
        .any(|p| p.status == "distributed" || p.distributed_at.is_some())
    {
        return Ok(Err(
            "Cannot delete an examination that has been distributed to centres.",
        ));
    }

    ExaminationItem::query()
        .filter(ExaminationItem::examination_id.eq(exam.id))
        .delete()
        .await?;
    ExaminationPool::query()
        .filter(ExaminationPool::examination_id.eq(exam.id))
        .delete()
        .await?;
    ExaminationSection::query()
        .filter(ExaminationSection::examination_id.eq(exam.id))
        .delete()
        .await?;
    ExaminationPackage::query()
        .filter(ExaminationPackage::examination_id.eq(exam.id))
        .delete()
        .await?;
    ExaminationWorkflowEvent::query()
        .filter(ExaminationWorkflowEvent::examination_id.eq(exam.id))
        .delete()
        .await?;

    let linked = Registration::query()
        .filter(Registration::examination_id.eq(exam.id))
        .get()
        .await?;
    for mut registration in linked {
        update!(registration {
            examination_id: None::<Uuid>,
        })
        .await?;
    }

    Examination::query()
        .filter(Examination::id.eq(exam.id))
        .filter(Examination::college_id.eq(exam.college_id))
        .delete()
        .await?;

    Ok(Ok(()))
}

async fn record_event(
    college_id: Uuid,
    examination_id: Uuid,
    actor: &User,
    action: &str,
    from_status: Option<String>,
    to_status: &str,
    notes: Option<String>,
    meta: Option<Value>,
) -> laravel::Result<()> {
    create!(ExaminationWorkflowEvent {
        id: laravel::str::uuid7(),
        college_id,
        examination_id,
        actor_user_id: Some(actor.id),
        from_status,
        to_status: to_status.to_string(),
        action: action.to_string(),
        notes,
        meta: meta.map(Json),
    })
    .await?;
    Ok(())
}

fn collect_fixed_question_ids(payload: &Value, out: &mut std::collections::HashSet<String>) {
    let push_items = |items: &Value, out: &mut std::collections::HashSet<String>| {
        if let Some(arr) = items.as_array() {
            for item in arr {
                if let Some(qid) = item
                    .get("question_id")
                    .and_then(|v| v.as_str())
                    .map(str::to_string)
                    .or_else(|| {
                        item.get("question")
                            .and_then(|q| q.get("id"))
                            .and_then(|v| v.as_str())
                            .map(str::to_string)
                    })
                {
                    out.insert(qid);
                }
            }
        }
    };
    if let Some(items) = payload.get("items") {
        push_items(items, out);
    }
    if let Some(sections) = payload.get("sections").and_then(|v| v.as_array()) {
        for section in sections {
            if let Some(items) = section.get("items") {
                push_items(items, out);
            }
        }
    }
}

async fn enrich_one_pool(
    pool: &mut Value,
    college_id: Uuid,
    exclude_question_ids: &std::collections::HashSet<String>,
) -> laravel::Result<()> {
    let Some(obj) = pool.as_object_mut() else {
        return Ok(());
    };
    let bank_id = match obj
        .get("bank_id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok())
    {
        Some(id) => id,
        None => {
            obj.insert("source_count".into(), json!(0));
            obj.insert("source_questions".into(), json!([]));
            return Ok(());
        }
    };

    let mut query = Question::query()
        .filter(Question::college_id.eq(college_id))
        .filter(Question::bank_id.eq(bank_id))
        .filter(Question::is_latest.eq(true))
        .filter(Question::status.eq("approved".to_string()))
        .with((
            Question::bank,
            Question::course,
            Question::topic,
            Question::options,
            Question::answer,
            Question::media,
            Question::tags,
        ));

    if let Some(topic_id) = obj
        .get("topic_id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok())
    {
        query = query.filter(Question::topic_id.eq(topic_id));
    }
    if let Some(difficulty) = obj
        .get("difficulty")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        query = query.filter(Question::difficulty.eq(difficulty.to_string()));
    }

    let rows = query.order_by(Question::created_at).get().await?;
    let sources: Vec<Value> = rows
        .iter()
        .filter(|q| !exclude_question_ids.contains(&q.id.to_string()))
        .map(question_presenter::candidate_safe)
        .collect();

    obj.insert("source_count".into(), json!(sources.len()));
    obj.insert("source_questions".into(), json!(sources));
    Ok(())
}

/// Snapshot approved bank questions into each pool so centres can materialise picks offline.
async fn attach_pool_source_questions(
    payload: &mut Value,
    college_id: Uuid,
) -> laravel::Result<()> {
    let mut exclude = std::collections::HashSet::new();
    collect_fixed_question_ids(payload, &mut exclude);

    if let Some(pools) = payload.get_mut("pools").and_then(|v| v.as_array_mut()) {
        for pool in pools.iter_mut() {
            enrich_one_pool(pool, college_id, &exclude).await?;
        }
    }
    if let Some(sections) = payload.get_mut("sections").and_then(|v| v.as_array_mut()) {
        for section in sections.iter_mut() {
            if let Some(pools) = section.get_mut("pools").and_then(|v| v.as_array_mut()) {
                for pool in pools.iter_mut() {
                    enrich_one_pool(pool, college_id, &exclude).await?;
                }
            }
        }
    }
    Ok(())
}

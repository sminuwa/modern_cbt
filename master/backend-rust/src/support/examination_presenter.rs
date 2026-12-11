use laravel::numeric::Decimal;
use serde_json::{Value, json};

use crate::models::{
    Examination, ExaminationItem, ExaminationPackage, ExaminationPool, ExaminationSection,
    ExaminationWorkflowEvent,
};
use crate::support::examination_service::{normalize_purpose, purpose_is_academic};
use crate::support::question_presenter;

pub fn validation(exam: &Examination, items: &[ExaminationItem], pools: &[ExaminationPool]) -> Value {
    let item_marks: f64 = items
        .iter()
        .map(|i| effective_marks(i).to_string().parse::<f64>().unwrap_or(0.0))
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
    let computed = ((item_marks + pool_marks) * 100.0).round() / 100.0;
    let configured = exam.total_marks.to_string().parse::<f64>().unwrap_or(0.0);
    let mut errors = Vec::new();
    let purpose = normalize_purpose(Some(&exam.purpose));

    if exam.duration_minutes < 1 {
        errors.push("Duration must be at least 1 minute.".to_string());
    }
    if exam.starts_at.is_none() {
        errors.push("Set the examination start date and time.".to_string());
    }
    if let (Some(start), Some(end)) = (&exam.starts_at, &exam.ends_at) {
        if end < start {
            errors.push("End date/time must be on or after the start.".to_string());
        }
    }
    if purpose_is_academic(&purpose) {
        if exam.course_id.is_none() {
            errors.push("Academic examinations require a course.".to_string());
        }
        if exam.session_id.is_none() {
            errors.push("Academic examinations require a session.".to_string());
        }
        if exam.semester_id.is_none() {
            errors.push("Academic examinations require a semester.".to_string());
        }
    }
    if items.is_empty() && pools.is_empty() {
        errors.push("Add at least one question or pool.".to_string());
    }
    if configured > 0.0 && (configured - computed).abs() > 0.01 {
        errors.push(format!(
            "Total marks ({configured}) does not match selected items/pools ({computed})."
        ));
    }
    let pool_picks: i32 = pools.iter().map(|p| i32::from(p.pick_count)).sum();
    json!({
        "ok": errors.is_empty(),
        "computed_marks": computed,
        "configured_marks": configured,
        "fixed_items": items.len(),
        "pool_picks": pool_picks,
        "errors": errors,
    })
}

pub fn effective_marks(item: &ExaminationItem) -> Decimal {
    if let Some(marks) = &item.marks {
        return marks.clone();
    }
    item.question.marks.clone()
}

pub fn summary(exam: &Examination) -> Value {
    json!({
        "id": exam.id,
        "college_id": exam.college_id,
        "title": exam.title,
        "purpose": normalize_purpose(Some(&exam.purpose)),
        "status": exam.status,
        "course_id": exam.course_id,
        "session_id": exam.session_id,
        "semester_id": exam.semester_id,
        "duration_minutes": exam.duration_minutes,
        "total_marks": exam.total_marks,
        "starts_at": exam.starts_at,
        "ends_at": exam.ends_at,
        "return_reason": exam.return_reason,
        "published_version": exam.published_version,
        "published_at": exam.published_at,
        "created_at": exam.created_at,
        "updated_at": exam.updated_at,
    })
}

fn base(exam: &Examination) -> Value {
    json!({
        "id": exam.id,
        "college_id": exam.college_id,
        "title": exam.title,
        "purpose": normalize_purpose(Some(&exam.purpose)),
        "description": exam.description,
        "instructions": exam.instructions,
        "course_id": exam.course_id,
        "department_id": exam.department_id,
        "session_id": exam.session_id,
        "semester_id": exam.semester_id,
        "duration_minutes": exam.duration_minutes,
        "starts_at": exam.starts_at,
        "ends_at": exam.ends_at,
        "total_marks": exam.total_marks,
        "negative_marking": exam.negative_marking,
        "negative_mark_value": exam.negative_mark_value,
        "attempt_limit": exam.attempt_limit,
        "shuffle_questions": exam.shuffle_questions,
        "shuffle_options": exam.shuffle_options,
        "status": exam.status,
        "return_reason": exam.return_reason,
        "review_notes": exam.review_notes,
        "reviewed_by": exam.reviewed_by,
        "reviewed_at": exam.reviewed_at,
        "approved_by": exam.approved_by,
        "approved_at": exam.approved_at,
        "published_by": exam.published_by,
        "published_at": exam.published_at,
        "published_version": exam.published_version,
        "content_sha256": exam.content_sha256,
        "eligibility": exam.eligibility.as_ref().map(|j| (**j).clone()),
        "assigned_centres": exam.assigned_centres.as_ref().map(|j| (**j).clone()),
        "meta": exam.meta.as_ref().map(|j| (**j).clone()),
        "created_by": exam.created_by,
        "updated_by": exam.updated_by,
        "created_at": exam.created_at,
        "updated_at": exam.updated_at,
    })
}

fn item_json(item: &ExaminationItem, candidate_safe: bool) -> Value {
    let question = if candidate_safe {
        question_presenter::candidate_safe(&item.question)
    } else {
        question_presenter::admin(&item.question)
    };
    json!({
        "id": item.id,
        "section_id": item.section_id,
        "question_id": item.question_id,
        "sort_order": item.sort_order,
        "marks": effective_marks(item),
        "question": question,
    })
}

fn pool_json(pool: &ExaminationPool) -> Value {
    let bank = match &*pool.bank {
        Some(b) => json!({ "id": b.id, "name": b.name }),
        None => Value::Null,
    };
    let topic = match &*pool.topic {
        Some(t) => json!({ "id": t.id, "name": t.name }),
        None => Value::Null,
    };
    json!({
        "id": pool.id,
        "section_id": pool.section_id,
        "bank_id": pool.bank_id,
        "bank": bank,
        "topic_id": pool.topic_id,
        "topic": topic,
        "difficulty": pool.difficulty,
        "pick_count": pool.pick_count,
        "marks_each": pool.marks_each,
        "title": pool.title,
        "filters": pool.filters.as_ref().map(|j| (**j).clone()),
        "sort_order": pool.sort_order,
    })
}

fn section_json(
    section: &ExaminationSection,
    items: &[ExaminationItem],
    pools: &[ExaminationPool],
    candidate_safe: bool,
) -> Value {
    let section_items: Vec<Value> = items
        .iter()
        .filter(|i| i.section_id == Some(section.id))
        .map(|i| item_json(i, candidate_safe))
        .collect();
    let section_pools: Vec<Value> = pools
        .iter()
        .filter(|p| p.section_id == Some(section.id))
        .map(pool_json)
        .collect();
    json!({
        "id": section.id,
        "title": section.title,
        "instructions": section.instructions,
        "sort_order": section.sort_order,
        "marks": section.marks,
        "shuffle_questions": section.shuffle_questions,
        "shuffle_options": section.shuffle_options,
        "items": section_items,
        "pools": section_pools,
    })
}

pub fn admin(
    exam: &Examination,
    sections: &[ExaminationSection],
    items: &[ExaminationItem],
    pools: &[ExaminationPool],
) -> Value {
    let mut row = base(exam);
    let obj = row.as_object_mut().unwrap();
    obj.insert(
        "sections".into(),
        json!(
            sections
                .iter()
                .map(|s| section_json(s, items, pools, false))
                .collect::<Vec<_>>()
        ),
    );
    obj.insert(
        "items".into(),
        json!(
            items
                .iter()
                .filter(|i| i.section_id.is_none())
                .map(|i| item_json(i, false))
                .collect::<Vec<_>>()
        ),
    );
    obj.insert(
        "pools".into(),
        json!(
            pools
                .iter()
                .filter(|p| p.section_id.is_none())
                .map(pool_json)
                .collect::<Vec<_>>()
        ),
    );
    obj.insert("validation".into(), validation(exam, items, pools));
    obj.insert("candidate_safe".into(), json!(false));
    row
}

pub fn preview(
    exam: &Examination,
    sections: &[ExaminationSection],
    items: &[ExaminationItem],
    pools: &[ExaminationPool],
) -> Value {
    let mut row = base(exam);
    let obj = row.as_object_mut().unwrap();
    obj.insert(
        "sections".into(),
        json!(
            sections
                .iter()
                .map(|s| section_json(s, items, pools, true))
                .collect::<Vec<_>>()
        ),
    );
    obj.insert(
        "items".into(),
        json!(
            items
                .iter()
                .filter(|i| i.section_id.is_none())
                .map(|i| item_json(i, true))
                .collect::<Vec<_>>()
        ),
    );
    obj.insert(
        "pools".into(),
        json!(
            pools
                .iter()
                .filter(|p| p.section_id.is_none())
                .map(pool_json)
                .collect::<Vec<_>>()
        ),
    );
    obj.insert("validation".into(), validation(exam, items, pools));
    obj.insert("candidate_safe".into(), json!(true));
    obj.insert(
        "preview_note".into(),
        json!("Answer keys and explanations are hidden in this preview."),
    );
    row
}

pub fn package(pkg: &ExaminationPackage, exam: Option<&Examination>) -> Value {
    let assigned = pkg
        .assigned_centres
        .as_ref()
        .map(|j| (**j).clone())
        .unwrap_or(json!([]));
    let examination = exam.map(|e| {
        json!({
            "id": e.id,
            "title": e.title,
            "status": e.status,
        })
    });
    json!({
        "id": pkg.id,
        "college_id": pkg.college_id,
        "examination_id": pkg.examination_id,
        "examination": examination,
        "version": pkg.version,
        "status": pkg.status,
        "title": pkg.title,
        "duration_minutes": pkg.duration_minutes,
        "item_count": pkg.item_count,
        "candidate_safe": pkg.candidate_safe,
        "content_sha256": pkg.content_sha256,
        "manifest": (*pkg.manifest).clone(),
        "signature": (*pkg.signature).clone(),
        "assigned_centres": assigned,
        "created_by": pkg.created_by,
        "distributed_at": pkg.distributed_at,
        "created_at": pkg.created_at,
        "updated_at": pkg.updated_at,
    })
}

pub fn workflow_event(event: &ExaminationWorkflowEvent) -> Value {
    json!({
        "id": event.id,
        "college_id": event.college_id,
        "examination_id": event.examination_id,
        "actor_user_id": event.actor_user_id,
        "from_status": event.from_status,
        "to_status": event.to_status,
        "action": event.action,
        "notes": event.notes,
        "meta": event.meta.as_ref().map(|j| (**j).clone()),
        "created_at": event.created_at,
        "updated_at": event.updated_at,
    })
}

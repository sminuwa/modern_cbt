use serde_json::{Value, json};

use crate::models::Question;

/// Admin / authoring projection — includes marking keys.
pub fn admin(question: &Question) -> Value {
    let mut row = base(question);
    let obj = row.as_object_mut().unwrap();
    obj.insert("explanation".into(), json!(question.explanation));
    obj.insert("options".into(), options(question, true));
    obj.insert(
        "answer".into(),
        match &*question.answer {
            Some(answer) => (*answer.payload).clone(),
            None => Value::Null,
        },
    );
    obj.insert("candidate_safe".into(), json!(false));
    row
}

/// Candidate-safe projection — never includes correct answers or key-revealing explanations.
pub fn candidate_safe(question: &Question) -> Value {
    let mut row = base(question);
    let obj = row.as_object_mut().unwrap();
    obj.insert("explanation".into(), Value::Null);
    obj.insert("options".into(), options(question, false));
    obj.insert("answer".into(), Value::Null);
    obj.insert("candidate_safe".into(), json!(true));
    row
}

fn options(question: &Question, with_keys: bool) -> Value {
    let rows: Vec<Value> = question
        .options
        .iter()
        .map(|o| {
            if with_keys {
                json!({
                    "id": o.id,
                    "label": o.label,
                    "content": o.content,
                    "sort_order": o.sort_order,
                    "is_correct": o.is_correct,
                })
            } else {
                json!({
                    "id": o.id,
                    "label": o.label,
                    "content": o.content,
                    "sort_order": o.sort_order,
                })
            }
        })
        .collect();
    json!(rows)
}

fn base(question: &Question) -> Value {
    let bank = json!({
        "id": question.bank.id,
        "name": question.bank.name,
    });

    let course = match &*question.course {
        Some(c) => json!({ "id": c.id, "code": c.code, "name": c.name }),
        None => Value::Null,
    };
    let topic = match &*question.topic {
        Some(t) => json!({ "id": t.id, "name": t.name }),
        None => Value::Null,
    };

    let tags: Vec<Value> = question
        .tags
        .iter()
        .map(|t| json!({ "id": t.id, "name": t.name, "slug": t.slug }))
        .collect();
    let media: Vec<Value> = question
        .media
        .iter()
        .map(|m| {
            json!({
                "id": m.id,
                "url": m.url,
                "path": m.path,
                "mime": m.mime,
                "alt": m.alt,
                "sort_order": m.sort_order,
            })
        })
        .collect();

    json!({
        "id": question.id,
        "college_id": question.college_id,
        "bank_id": question.bank_id,
        "bank": bank,
        "department_id": question.department_id,
        "course_id": question.course_id,
        "course": course,
        "topic_id": question.topic_id,
        "topic": topic,
        "root_question_id": question.root_question_id.unwrap_or(question.id),
        "type": question.question_type,
        "stem": question.stem,
        "stem_format": question.stem_format,
        "marks": question.marks,
        "difficulty": question.difficulty,
        "status": question.status,
        "version": question.version,
        "is_latest": question.is_latest,
        "is_locked": question.is_locked,
        "author_user_id": question.author_user_id,
        "reviewed_by": question.reviewed_by,
        "reviewed_at": question.reviewed_at,
        "meta": question.meta.as_ref().map(|m| (**m).clone()),
        "tags": tags,
        "media": media,
        "created_at": question.created_at,
        "updated_at": question.updated_at,
    })
}

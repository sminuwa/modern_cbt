use serde_json::{Value, json};

use crate::models::Registration;

pub fn summary(row: &Registration) -> Value {
    let c = &*row.candidate;
    let candidate = json!({
        "id": c.id,
        "candidate_number": c.candidate_number,
        "candidate_type": c.candidate_type,
        "first_name": c.first_name,
        "last_name": c.last_name,
        "other_names": c.other_names,
        "email": c.email,
        "status": c.status,
    });

    let course = match &*row.course {
        Some(c) => json!({
            "id": c.id,
            "code": c.code,
            "name": c.name,
        }),
        None => Value::Null,
    };

    let session = match &*row.session {
        Some(s) => json!({
            "id": s.id,
            "code": s.code,
            "name": s.name,
        }),
        None => Value::Null,
    };

    let semester = match &*row.semester {
        Some(s) => json!({
            "id": s.id,
            "name": s.name,
        }),
        None => Value::Null,
    };

    let examination = match &*row.examination {
        Some(e) => json!({
            "id": e.id,
            "title": e.title,
            "status": e.status,
        }),
        None => Value::Null,
    };

    json!({
        "id": row.id,
        "college_id": row.college_id,
        "candidate_id": row.candidate_id,
        "candidate": candidate,
        "mode": row.mode,
        "label": row.label,
        "examination_id": row.examination_id,
        "examination": examination,
        "course_id": row.course_id,
        "course": course,
        "session_id": row.session_id,
        "session": session,
        "semester_id": row.semester_id,
        "semester": semester,
        "status": row.status,
        "registered_at": row.registered_at,
        "meta": row.meta.as_ref().map(|j| (**j).clone()),
        "created_at": row.created_at,
        "updated_at": row.updated_at,
    })
}

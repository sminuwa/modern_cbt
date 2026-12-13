//! Phase 18 — persist scored examination results from centre inbound events.

use laravel::db::Json as DbJson;
use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::{json, Value};

use crate::models::{
    Candidate, Examination, ExaminationPackage, ExaminationResult,
};
use crate::support::scoring_service::{
    self, normalize_answers_object, parse_submission_payload, ScoreOutcome, SubmissionFields,
};

#[derive(Debug, Clone)]
pub struct UpsertResult {
    pub result: ExaminationResult,
    pub created: bool,
    pub skipped: bool,
    pub reason: Option<&'static str>,
}

async fn resolve_candidate_name(
    college_id: Uuid,
    candidate_number: &str,
    fallback: Option<String>,
) -> laravel::Result<Option<String>> {
    if let Some(name) = fallback.filter(|s| !s.trim().is_empty()) {
        return Ok(Some(name));
    }
    let Some(candidate) = Candidate::query()
        .filter(Candidate::college_id.eq(college_id))
        .filter(Candidate::candidate_number.eq(candidate_number.to_string()))
        .first()
        .await?
    else {
        return Ok(None);
    };
    let full = [
        candidate.first_name.as_str(),
        candidate.other_names.as_deref().unwrap_or(""),
        candidate.last_name.as_str(),
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" ");
    Ok(if full.is_empty() { None } else { Some(full) })
}

pub async fn upsert_from_submission(
    package: &ExaminationPackage,
    centre_id: Option<Uuid>,
    fields: &SubmissionFields,
    inbound_event_id: Option<Uuid>,
    force_provisional: bool,
) -> laravel::Result<Result<UpsertResult, String>> {
    let scored = match scoring_service::score_examination(package.examination_id, &fields.answers)
        .await?
    {
        Ok(s) => s,
        Err(message) => return Ok(Err(message)),
    };
    persist_score(
        package,
        centre_id,
        fields,
        inbound_event_id,
        scored,
        force_provisional,
    )
    .await
}

async fn persist_score(
    package: &ExaminationPackage,
    centre_id: Option<Uuid>,
    fields: &SubmissionFields,
    inbound_event_id: Option<Uuid>,
    scored: ScoreOutcome,
    force_provisional: bool,
) -> laravel::Result<Result<UpsertResult, String>> {
    let candidate_name =
        resolve_candidate_name(package.college_id, &fields.candidate_number, fields.candidate_name.clone())
            .await?;
    let answers = DbJson(normalize_answers_object(&fields.answers));
    let question_scores = DbJson(scored.question_scores.clone());
    let marked = fields
        .marked_for_review
        .clone()
        .map(DbJson);
    let now = laravel::now();

    // One official result per exam + candidate (package versions must not duplicate rows).
    let existing = ExaminationResult::query()
        .filter(ExaminationResult::examination_id.eq(package.examination_id))
        .filter(ExaminationResult::candidate_number.eq(fields.candidate_number.clone()))
        .first()
        .await?;

    if let Some(mut row) = existing {
        if !force_provisional && matches!(row.status.as_str(), "approved" | "published") {
            return Ok(Ok(UpsertResult {
                result: row,
                created: false,
                skipped: true,
                reason: Some("already_finalized"),
            }));
        }
        let centre = centre_id.or(row.centre_id);
        let name = candidate_name.clone().or_else(|| row.candidate_name.clone());
        let inbound = inbound_event_id.or(row.inbound_event_id);
        if force_provisional {
            update!(row {
                package_id: package.id,
                centre_id: centre,
                candidate_name: name,
                attempt_status: "submitted".to_string(),
                raw_score: scored.raw_score.clone(),
                total_marks: scored.total_marks.clone(),
                percentage: scored.percentage.clone(),
                answers: answers,
                question_scores: question_scores,
                marked_for_review: marked.clone(),
                scoring_version: "1".to_string(),
                scored_at: now,
                inbound_event_id: inbound,
                status: "provisional".to_string(),
                approved_at: None::<laravel::time::Timestamp>,
                approved_by: None::<i64>,
                published_at: None::<laravel::time::Timestamp>,
                published_by: None::<i64>,
            })
            .await?;
        } else {
            update!(row {
                package_id: package.id,
                centre_id: centre,
                candidate_name: name,
                attempt_status: "submitted".to_string(),
                raw_score: scored.raw_score.clone(),
                total_marks: scored.total_marks.clone(),
                percentage: scored.percentage.clone(),
                answers: answers,
                question_scores: question_scores,
                marked_for_review: marked.clone(),
                scoring_version: "1".to_string(),
                scored_at: now,
                inbound_event_id: inbound,
                status: "provisional".to_string(),
            })
            .await?;
        }
        return Ok(Ok(UpsertResult {
            result: row,
            created: false,
            skipped: false,
            reason: None,
        }));
    }

    let row = create!(ExaminationResult {
        id: laravel::str::uuid7(),
        college_id: package.college_id,
        examination_id: package.examination_id,
        package_id: package.id,
        centre_id,
        candidate_number: fields.candidate_number.clone(),
        candidate_name,
        attempt_status: "submitted".to_string(),
        raw_score: scored.raw_score,
        total_marks: scored.total_marks,
        percentage: scored.percentage,
        pass: None::<bool>,
        grade: None::<String>,
        status: "provisional".to_string(),
        answers,
        question_scores,
        marked_for_review: marked,
        scoring_version: "1".to_string(),
        scored_at: now,
        approved_at: None::<laravel::time::Timestamp>,
        approved_by: None::<i64>,
        published_at: None::<laravel::time::Timestamp>,
        published_by: None::<i64>,
        inbound_event_id,
    })
    .await?;

    Ok(Ok(UpsertResult {
        result: row,
        created: true,
        skipped: false,
        reason: None,
    }))
}

/// Score a newly stored inbound centre event when it is a submission.
pub async fn maybe_score_inbound_event(
    entity_type: &str,
    payload: &Value,
    centre_id: Uuid,
    event_id: Uuid,
) -> laravel::Result<Option<UpsertResult>> {
    if !scoring_service::should_score_inbound(entity_type, payload) {
        return Ok(None);
    }
    let Some(fields) = parse_submission_payload(payload) else {
        tracing::warn!(%event_id, "submission inbound missing package/candidate; skip scoring");
        return Ok(None);
    };
    let Some(package) = ExaminationPackage::query()
        .filter(ExaminationPackage::id.eq(fields.package_id))
        .first()
        .await?
    else {
        tracing::warn!(
            %event_id,
            package_id = %fields.package_id,
            "submission package not found; skip scoring"
        );
        return Ok(None);
    };

    match upsert_from_submission(
        &package,
        Some(centre_id),
        &fields,
        Some(event_id),
        false,
    )
    .await?
    {
        Ok(result) => Ok(Some(result)),
        Err(message) => {
            tracing::warn!(%event_id, error = %message, "scoring failed for inbound submission");
            Ok(None)
        }
    }
}

pub async fn reprocess_exam_inbound(
    college_id: Uuid,
    exam: &Examination,
    limit: usize,
) -> laravel::Result<Value> {
    let packages = ExaminationPackage::query()
        .filter(ExaminationPackage::college_id.eq(college_id))
        .filter(ExaminationPackage::examination_id.eq(exam.id))
        .get()
        .await?;
    let package_ids: Vec<Uuid> = packages.iter().map(|p| p.id).collect();
    if package_ids.is_empty() {
        return Ok(json!({
            "processed": 0,
            "scored": 0,
            "skipped": 0,
            "errors": ["No packages for this examination."],
        }));
    }

    use crate::models::CentreSyncInboundEvent;
    let events = CentreSyncInboundEvent::query()
        .filter(CentreSyncInboundEvent::entity_type.is_in(vec![
            "submission".to_string(),
            "submissions".to_string(),
            "answers".to_string(),
            "answer".to_string(),
        ]))
        .order_by(CentreSyncInboundEvent::created_at.desc())
        .get()
        .await?;
    let cap = limit.max(1).min(500);

    let mut processed = 0usize;
    let mut scored = 0usize;
    let mut skipped = 0usize;
    let mut errors: Vec<String> = Vec::new();

    for event in events.into_iter().take(cap * 4) {
        if processed >= cap {
            break;
        }
        let et = event.entity_type.to_ascii_lowercase();
        if et != "submission" && et != "submissions" && et != "answers" && et != "answer" {
            continue;
        }
        let payload = (*event.payload).clone();
        let Some(fields) = parse_submission_payload(&payload) else {
            continue;
        };
        if !package_ids.contains(&fields.package_id) {
            continue;
        }
        if !scoring_service::should_score_inbound(&event.entity_type, &payload) {
            skipped += 1;
            continue;
        }
        processed += 1;
        let Some(package) = packages.iter().find(|p| p.id == fields.package_id) else {
            skipped += 1;
            continue;
        };
        match upsert_from_submission(
            package,
            Some(event.centre_id),
            &fields,
            Some(event.event_id),
            true,
        )
        .await?
        {
            Ok(u) if u.skipped => skipped += 1,
            Ok(_) => scored += 1,
            Err(message) => errors.push(format!("{}: {message}", fields.candidate_number)),
        }
    }

    Ok(json!({
        "processed": processed,
        "scored": scored,
        "skipped": skipped,
        "errors": errors,
    }))
}

/// Prefer published > approved > provisional, then latest `scored_at`.
pub fn status_rank(status: &str) -> u8 {
    match status {
        "published" => 3,
        "approved" => 2,
        _ => 1,
    }
}

/// Keep one canonical row per (examination_id, candidate_number).
pub fn dedupe_canonical(mut rows: Vec<ExaminationResult>) -> Vec<ExaminationResult> {
    rows.sort_by(|a, b| {
        status_rank(&b.status)
            .cmp(&status_rank(&a.status))
            .then(b.scored_at.cmp(&a.scored_at))
            .then(b.raw_score.cmp(&a.raw_score))
    });
    let mut seen = std::collections::HashSet::new();
    rows.retain(|row| {
        seen.insert((
            row.examination_id,
            row.candidate_number.to_ascii_lowercase(),
        ))
    });
    rows
}

pub fn summary(row: &ExaminationResult, exam_title: Option<&str>) -> Value {
    json!({
        "id": row.id,
        "college_id": row.college_id,
        "examination_id": row.examination_id,
        "examination_title": exam_title,
        "package_id": row.package_id,
        "centre_id": row.centre_id,
        "candidate_number": row.candidate_number,
        "candidate_name": row.candidate_name,
        "attempt_status": row.attempt_status,
        "raw_score": row.raw_score,
        "total_marks": row.total_marks,
        "percentage": row.percentage,
        "pass": row.pass,
        "grade": row.grade,
        "status": row.status,
        "scoring_version": row.scoring_version,
        "scored_at": row.scored_at,
        "approved_at": row.approved_at,
        "approved_by": row.approved_by,
        "published_at": row.published_at,
        "published_by": row.published_by,
        "inbound_event_id": row.inbound_event_id,
        "created_at": row.created_at,
        "updated_at": row.updated_at,
    })
}

pub fn detail(row: &ExaminationResult, exam_title: Option<&str>) -> Value {
    let mut base = summary(row, exam_title);
    if let Some(obj) = base.as_object_mut() {
        obj.insert("answers".into(), (*row.answers).clone());
        obj.insert("question_scores".into(), (*row.question_scores).clone());
        obj.insert(
            "marked_for_review".into(),
            row.marked_for_review
                .as_ref()
                .map(|j| (**j).clone())
                .unwrap_or(Value::Null),
        );
    }
    base
}

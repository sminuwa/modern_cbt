//! Phase 18 — Master-side scoring from centre submission answers.

use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{json, Map, Value};
use std::collections::HashSet;

use crate::models::{Examination, ExaminationItem, ExaminationPool, Question};
use crate::support::examination_presenter;
use crate::support::question_types;

#[derive(Debug, Clone)]
pub struct ScoreOutcome {
    pub raw_score: Decimal,
    pub total_marks: Decimal,
    pub percentage: Option<Decimal>,
    pub question_scores: Value,
}

fn dec(n: f64) -> Decimal {
    format!("{:.2}", n)
        .parse::<Decimal>()
        .unwrap_or_else(|_| "0.00".parse().unwrap())
}

fn f64_of(d: &Decimal) -> f64 {
    d.to_string().parse::<f64>().unwrap_or(0.0)
}

fn normalize_label(s: &str) -> String {
    s.trim().to_string()
}

fn selected_labels(raw: &Value) -> Vec<String> {
    match raw {
        Value::Null => Vec::new(),
        Value::String(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                return Vec::new();
            }
            // Multi-select: comma-separated labels from the Candidate Client.
            if trimmed.contains(',') {
                trimmed
                    .split(',')
                    .map(|p| normalize_label(p))
                    .filter(|p| !p.is_empty())
                    .collect()
            } else {
                vec![normalize_label(trimmed)]
            }
        }
        Value::Array(arr) => arr
            .iter()
            .filter_map(|v| match v {
                Value::String(s) => {
                    let t = normalize_label(s);
                    if t.is_empty() {
                        None
                    } else {
                        Some(t)
                    }
                }
                Value::Object(o) => o
                    .get("label")
                    .or_else(|| o.get("id"))
                    .and_then(|x| x.as_str())
                    .map(normalize_label)
                    .filter(|s| !s.is_empty()),
                _ => v.as_str().map(normalize_label).filter(|s| !s.is_empty()),
            })
            .collect(),
        Value::Object(o) => {
            if let Some(arr) = o.get("selected").or_else(|| o.get("labels")) {
                return selected_labels(arr);
            }
            o.get("label")
                .or_else(|| o.get("id"))
                .or_else(|| o.get("value"))
                .and_then(|x| x.as_str())
                .map(normalize_label)
                .filter(|s| !s.is_empty())
                .into_iter()
                .collect()
        }
        _ => raw
            .as_str()
            .map(normalize_label)
            .filter(|s| !s.is_empty())
            .into_iter()
            .collect(),
    }
}

fn answer_text(raw: &Value) -> String {
    match raw {
        Value::String(s) => s.trim().to_string(),
        Value::Object(o) => o
            .get("text")
            .or_else(|| o.get("value"))
            .or_else(|| o.get("answer"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string(),
        Value::Array(arr) => arr
            .iter()
            .filter_map(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(", "),
        _ => raw
            .as_str()
            .unwrap_or("")
            .trim()
            .to_string(),
    }
}

fn lookup_answer<'a>(
    answers: &'a Map<String, Value>,
    item_id: &Uuid,
    question_id: &Uuid,
) -> Option<&'a Value> {
    let item_key = item_id.to_string();
    let q_key = question_id.to_string();
    answers
        .get(&item_key)
        .or_else(|| answers.get(&q_key))
        .or_else(|| {
            answers.iter().find_map(|(k, v)| {
                if k.eq_ignore_ascii_case(&item_key) || k.eq_ignore_ascii_case(&q_key) {
                    Some(v)
                } else {
                    None
                }
            })
        })
}

fn option_matches(opt_label: Option<&str>, opt_id: &Uuid, selected: &[String]) -> bool {
    selected.iter().any(|s| {
        let needle = s.trim();
        if needle.is_empty() {
            return false;
        }
        if let Some(label) = opt_label {
            if label.eq_ignore_ascii_case(needle) {
                return true;
            }
        }
        needle.eq_ignore_ascii_case(&opt_id.to_string())
    })
}

fn score_objective_single(
    question: &Question,
    selected: &[String],
    marks: f64,
) -> (f64, bool, bool) {
    // (awarded, is_correct, answered)
    if selected.is_empty() {
        return (0.0, false, false);
    }
    let correct: Vec<_> = question
        .options
        .iter()
        .filter(|o| o.is_correct)
        .collect();
    if correct.is_empty() {
        return (0.0, false, true);
    }
    // Single / true-false: one correct option.
    let ok = correct.iter().any(|o| {
        option_matches(o.label.as_deref(), &o.id, selected)
    }) && selected.len() == 1;
    if ok {
        (marks, true, true)
    } else {
        (0.0, false, true)
    }
}

fn score_objective_multi(
    question: &Question,
    selected: &[String],
    marks: f64,
) -> (f64, bool, bool) {
    if selected.is_empty() {
        return (0.0, false, false);
    }
    let correct_ids: HashSet<String> = question
        .options
        .iter()
        .filter(|o| o.is_correct)
        .map(|o| {
            o.label
                .clone()
                .unwrap_or_else(|| o.id.to_string())
                .trim()
                .to_ascii_lowercase()
        })
        .collect();
    let selected_set: HashSet<String> = selected
        .iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    // Also accept option UUIDs for correct options.
    let mut expanded_correct = correct_ids.clone();
    for o in question.options.iter().filter(|o| o.is_correct) {
        expanded_correct.insert(o.id.to_string().to_ascii_lowercase());
    }
    let ok = !expanded_correct.is_empty()
        && selected_set.len() == correct_ids.len()
        && selected_set.iter().all(|s| expanded_correct.contains(s));
    if ok {
        (marks, true, true)
    } else {
        (0.0, false, true)
    }
}

fn accepted_list(payload: &Value) -> (Vec<String>, bool) {
    let case_sensitive = payload
        .get("case_sensitive")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let accepted = payload
        .get("accepted")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(|s| s.trim().to_string()))
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    (accepted, case_sensitive)
}

fn score_text_exact(payload: &Value, given: &str, marks: f64) -> (f64, bool, bool) {
    if given.trim().is_empty() {
        return (0.0, false, false);
    }
    let (accepted, case_sensitive) = accepted_list(payload);
    if accepted.is_empty() {
        return (0.0, false, true);
    }
    let ok = accepted.iter().any(|a| {
        if case_sensitive {
            a == given.trim()
        } else {
            a.eq_ignore_ascii_case(given.trim())
        }
    });
    if ok {
        (marks, true, true)
    } else {
        (0.0, false, true)
    }
}

fn answers_map(answers: &Value) -> Map<String, Value> {
    match answers {
        Value::Object(m) => m.clone(),
        _ => Map::new(),
    }
}

/// Runtime materialises pool picks as `pool:{pool_id}:{question_id}`.
fn parse_pool_answer_key(key: &str) -> Option<(Uuid, Uuid)> {
    let rest = key.strip_prefix("pool:")?;
    let (pool_s, q_s) = rest.split_once(':')?;
    let pool_id = Uuid::parse_str(pool_s.trim()).ok()?;
    let question_id = Uuid::parse_str(q_s.trim()).ok()?;
    Some((pool_id, question_id))
}

fn score_loaded_question(
    question: &Question,
    marks: f64,
    selected_raw: Option<&Value>,
    item_id: Value,
    from_pool_id: Option<Uuid>,
) -> (f64, bool, bool, bool, Value, Value) {
    let q_type = question.question_type.as_str();
    let (awarded, is_correct, answered, needs_manual, detail) = match q_type {
        "single_choice" | "true_false" | "image" | "mathematical" => {
            let labels = selected_raw.map(selected_labels).unwrap_or_default();
            let (awarded, is_correct, answered) =
                score_objective_single(question, &labels, marks);
            (
                awarded,
                is_correct,
                answered,
                false,
                json!({ "selected": labels }),
            )
        }
        "multiple_select" => {
            let labels = selected_raw.map(selected_labels).unwrap_or_default();
            let (awarded, is_correct, answered) =
                score_objective_multi(question, &labels, marks);
            (
                awarded,
                is_correct,
                answered,
                false,
                json!({ "selected": labels }),
            )
        }
        "fill_blank" | "short_answer" => {
            let text = selected_raw.map(answer_text).unwrap_or_default();
            let payload = match &*question.answer {
                Some(answer) => (*answer.payload).clone(),
                None => json!({}),
            };
            let (awarded, is_correct, answered) = score_text_exact(&payload, &text, marks);
            (
                awarded,
                is_correct,
                answered,
                false,
                json!({ "given": text }),
            )
        }
        "essay" | "matching" | "ordering" | _ => {
            let given = selected_raw.cloned().unwrap_or(Value::Null);
            let answered = !matches!(given, Value::Null)
                && !(given.is_string() && given.as_str().unwrap_or("").trim().is_empty());
            (
                0.0,
                false,
                answered,
                true,
                json!({ "given": given, "reason": "needs_manual" }),
            )
        }
    };

    let row = json!({
        "item_id": item_id,
        "question_id": question.id,
        "from_pool_id": from_pool_id,
        "type": q_type,
        "marks": marks,
        "awarded": awarded,
        "correct": is_correct,
        "answered": answered,
        "needs_manual": needs_manual,
        "detail": detail,
    });
    (awarded, is_correct, answered, needs_manual, row, json!(q_type))
}

/// Score an examination attempt given a map of item/question id → selected answer.
/// Includes Runtime pool picks keyed as `pool:{pool_id}:{question_id}`.
pub async fn score_examination(
    examination_id: Uuid,
    answers: &Value,
) -> laravel::Result<Result<ScoreOutcome, String>> {
    let Some(exam) = Examination::query()
        .filter(Examination::id.eq(examination_id))
        .first()
        .await?
    else {
        return Ok(Err("Examination not found.".into()));
    };

    let items = ExaminationItem::query()
        .filter(ExaminationItem::examination_id.eq(examination_id))
        .with(
            ExaminationItem::question.with((Question::options, Question::answer)),
        )
        .order_by(ExaminationItem::sort_order)
        .get()
        .await?;

    let pools = ExaminationPool::query()
        .filter(ExaminationPool::examination_id.eq(examination_id))
        .get()
        .await?;

    if items.is_empty() && pools.is_empty() {
        return Ok(Err("Examination has no items or pools to score.".into()));
    }

    let map = answers_map(answers);
    let mut raw = 0.0_f64;
    let mut scored_marks = 0.0_f64;
    let mut wrong_objective = 0_u32;
    let mut breakdown: Vec<Value> = Vec::new();
    let mut scored_question_ids: HashSet<String> = HashSet::new();
    let mut consumed_answer_keys: HashSet<String> = HashSet::new();

    for item in &items {
        let question: &Question = &item.question;
        let marks = f64_of(&examination_presenter::effective_marks(item));
        scored_marks += marks;

        let selected_raw = lookup_answer(&map, &item.id, &question.id);
        if let Some(v) = map.get(&item.id.to_string()) {
            let _ = v;
            consumed_answer_keys.insert(item.id.to_string());
        }
        consumed_answer_keys.insert(question.id.to_string());
        if let Some((k, _)) = map.iter().find(|(k, _)| {
            k.eq_ignore_ascii_case(&item.id.to_string())
                || k.eq_ignore_ascii_case(&question.id.to_string())
        }) {
            consumed_answer_keys.insert(k.clone());
        }

        let (awarded, is_correct, answered, needs_manual, row, q_type_val) =
            score_loaded_question(
                question,
                marks,
                selected_raw,
                json!(item.id),
                None,
            );
        let q_type = q_type_val.as_str().unwrap_or("");

        if question_types::uses_options(q_type)
            || matches!(q_type, "fill_blank" | "short_answer")
        {
            if answered && !is_correct && !needs_manual {
                wrong_objective += 1;
            }
        }

        raw += awarded;
        scored_question_ids.insert(question.id.to_string());
        breakdown.push(row);
    }

    // Pool picks presented at the centre (not stored as examination_items).
    let pool_by_id: std::collections::HashMap<Uuid, &ExaminationPool> =
        pools.iter().map(|p| (p.id, p)).collect();

    let mut pool_question_ids: Vec<Uuid> = Vec::new();
    let mut pool_answer_refs: Vec<(String, Uuid, Uuid)> = Vec::new();
    for (key, _) in &map {
        if consumed_answer_keys.contains(key) {
            continue;
        }
        if let Some((pool_id, question_id)) = parse_pool_answer_key(key) {
            if scored_question_ids.contains(&question_id.to_string()) {
                continue;
            }
            pool_answer_refs.push((key.clone(), pool_id, question_id));
            if !pool_question_ids.contains(&question_id) {
                pool_question_ids.push(question_id);
            }
        }
    }

    if !pool_question_ids.is_empty() {
        let mut questions_by_id: std::collections::HashMap<Uuid, Question> =
            std::collections::HashMap::new();
        for qid in &pool_question_ids {
            if let Some(q) = Question::query()
                .filter(Question::id.eq(*qid))
                .with((Question::options, Question::answer))
                .first()
                .await?
            {
                questions_by_id.insert(*qid, q);
            }
        }

        for (key, pool_id, question_id) in pool_answer_refs {
            let Some(question) = questions_by_id.get(&question_id) else {
                breakdown.push(json!({
                    "item_id": key,
                    "question_id": question_id,
                    "from_pool_id": pool_id,
                    "type": "unknown",
                    "marks": 0.0,
                    "awarded": 0.0,
                    "correct": false,
                    "answered": true,
                    "needs_manual": true,
                    "detail": { "reason": "question_not_found" },
                }));
                continue;
            };
            let marks = pool_by_id
                .get(&pool_id)
                .and_then(|p| p.marks_each.as_ref())
                .map(f64_of)
                .unwrap_or_else(|| f64_of(&question.marks));
            scored_marks += marks;
            let selected_raw = map.get(&key);
            let (awarded, is_correct, answered, needs_manual, row, q_type_val) =
                score_loaded_question(
                    question,
                    marks,
                    selected_raw,
                    json!(key),
                    Some(pool_id),
                );
            let q_type = q_type_val.as_str().unwrap_or("");
            if question_types::uses_options(q_type)
                || matches!(q_type, "fill_blank" | "short_answer")
            {
                if answered && !is_correct && !needs_manual {
                    wrong_objective += 1;
                }
            }
            raw += awarded;
            scored_question_ids.insert(question_id.to_string());
            breakdown.push(row);
        }
    }

    // Prefer configured paper total (fixed + all pool picks); fall back to scored rows.
    let configured_total = f64_of(&exam.total_marks);
    let pool_configured: f64 = pools
        .iter()
        .map(|p| {
            let each = p
                .marks_each
                .as_ref()
                .map(f64_of)
                .unwrap_or(1.0);
            each * f64::from(p.pick_count)
        })
        .sum();
    let fixed_configured: f64 = items
        .iter()
        .map(|i| f64_of(&examination_presenter::effective_marks(i)))
        .sum();
    let structure_total = fixed_configured + pool_configured;
    let total = if configured_total > 0.0 {
        configured_total
    } else if structure_total > 0.0 {
        structure_total
    } else {
        scored_marks
    };

    if exam.negative_marking {
        let penalty = f64_of(&exam.negative_mark_value) * f64::from(wrong_objective);
        raw -= penalty;
    }
    if raw < 0.0 {
        raw = 0.0;
    }

    let percentage = if total > 0.0 {
        Some(dec((raw / total) * 100.0))
    } else {
        None
    };

    Ok(Ok(ScoreOutcome {
        raw_score: dec(raw),
        total_marks: dec(total),
        percentage,
        question_scores: json!(breakdown),
    }))
}

/// Extract package_id / candidate_number / answers / marked_for_review from a centre sync envelope payload.
pub fn parse_submission_payload(payload: &Value) -> Option<SubmissionFields> {
    let package_id = payload
        .get("package_id")
        .or_else(|| payload.get("exam_id"))
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<Uuid>().ok())?;
    let candidate_number = payload
        .get("candidate_number")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())?
        .to_string();

    let inner = payload.get("payload").unwrap_or(payload);
    let answers = inner
        .get("answers")
        .cloned()
        .or_else(|| payload.get("answers").cloned())
        .unwrap_or(json!({}));
    let marked_for_review = inner
        .get("marked_for_review")
        .cloned()
        .or_else(|| payload.get("marked_for_review").cloned());
    let candidate_name = payload
        .get("candidate_name")
        .or_else(|| inner.get("candidate_name"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let submitted = inner.get("submitted_at").is_some()
        || payload.get("submitted_at").is_some()
        || inner
            .get("status")
            .and_then(|v| v.as_str())
            .map(|s| s.eq_ignore_ascii_case("submitted"))
            .unwrap_or(false);

    Some(SubmissionFields {
        package_id,
        candidate_number,
        candidate_name,
        answers,
        marked_for_review,
        submitted,
    })
}

#[derive(Debug, Clone)]
pub struct SubmissionFields {
    pub package_id: Uuid,
    pub candidate_number: String,
    pub candidate_name: Option<String>,
    pub answers: Value,
    pub marked_for_review: Option<Value>,
    pub submitted: bool,
}

pub fn should_score_inbound(entity_type: &str, payload: &Value) -> bool {
    let et = entity_type.trim().to_ascii_lowercase();
    if et == "submission" || et == "submissions" {
        return true;
    }
    if et == "answers" || et == "answer" {
        if let Some(fields) = parse_submission_payload(payload) {
            return fields.submitted;
        }
    }
    false
}

/// Resolve answers keyed by item/question for logging/storage (pass-through object).
pub fn normalize_answers_object(answers: &Value) -> Value {
    match answers {
        Value::Object(_) => answers.clone(),
        _ => json!({}),
    }
}

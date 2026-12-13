//! Public LAN APIs for the Candidate Client (Phase 14).
//! Not under `/admin` — reachable from examination workstations.

use std::net::SocketAddr;

use axum::{
    extract::{ConnectInfo, Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::ops::{
    apply_candidate_session_action, candidate_password_matches, check_in, centre_config_for_candidate,
    clear_workstation_occupancy, ensure_live_candidate_session, eligible_exams_for_candidate,
    evaluate_candidate_attempt, find_attendance, find_roster_candidate, latest_candidate_answers,
    load_candidate_paper, load_roster_meta, persist_candidate_answers, register_workstation,
    set_workstation_occupancy, update_attendance_camera, CandidateSessionAction,
};
use crate::routes::ops::OpsError;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct LoginBody {
    pub candidate_number: String,
    /// V1 hall password = candidate first name (case-insensitive).
    pub password: String,
    pub device_id: Option<String>,
    pub display_name: Option<String>,
    pub client_version: Option<String>,
}

/// Authenticate with candidate number + first-name password against the local roster.
pub async fn login(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(body): Json<LoginBody>,
) -> Result<Json<Value>, OpsError> {
    let number = body.candidate_number.trim();
    let password = body.password.trim();
    if number.is_empty() {
        return Err(OpsError::msg(
            StatusCode::BAD_REQUEST,
            "candidate_required",
            "Candidate number is required.",
        ));
    }
    if password.is_empty() {
        return Err(OpsError::msg(
            StatusCode::BAD_REQUEST,
            "password_required",
            "Password is required.",
        ));
    }
    let eligible = eligible_exams_for_candidate(&state.pool, number)
        .await
        .map_err(OpsError::from)?;
    if eligible.is_empty() {
        return Err(OpsError::msg(
            StatusCode::FORBIDDEN,
            "not_eligible",
            "No open examination found for this candidate number at this centre.",
        ));
    }

    let mut authenticated = false;
    for (exam, cand) in &eligible {
        let meta = load_roster_meta(&state.pool, &exam.package_id, &cand.candidate_number)
            .await
            .map_err(OpsError::from)?;
        if candidate_password_matches(&meta, &cand.candidate_name, password) {
            authenticated = true;
            break;
        }
    }
    if !authenticated {
        return Err(OpsError::msg(
            StatusCode::UNAUTHORIZED,
            "invalid_credentials",
            "Invalid candidate number or password.",
        ));
    }

    let centre_name = state.link.read().await.centre_name.clone();
    let primary = &eligible[0].1;
    let primary_meta = load_roster_meta(&state.pool, &eligible[0].0.package_id, &primary.candidate_number)
        .await
        .map_err(OpsError::from)?;
    let profile = candidate_profile_json(primary, &primary_meta);

    let mut exams: Vec<Value> = Vec::with_capacity(eligible.len());
    for (exam, cand) in &eligible {
        let gate = evaluate_candidate_attempt(
            &state.pool,
            &exam.package_id,
            &cand.candidate_number,
            cand.locked,
            cand.attempt_status.as_deref(),
        )
        .await
        .map_err(OpsError::from)?;
        exams.push(json!({
            "package_id": exam.package_id,
            "title": exam.title,
            "version": exam.version,
            "schedule": exam.schedule,
            "readiness": exam.readiness,
            "duration_minutes": exam.schedule.get("duration_minutes").cloned().unwrap_or(json!(null)),
            "attempt_limit": gate.attempt_limit,
            "attempts_used": gate.attempts_used,
            "can_start": gate.can_start,
            "can_resume": gate.can_resume,
            "attempts_exhausted": gate.attempts_exhausted,
            "candidate": {
                "candidate_number": cand.candidate_number,
                "candidate_name": cand.candidate_name,
                "registration_status": cand.registration_status,
                "attempt_status": cand.attempt_status,
                "locked": cand.locked,
                "extra_minutes": cand.extra_minutes,
            }
        }));
    }
    let centre_config = centre_config_for_candidate(&state.pool)
        .await
        .map_err(OpsError::from)?;

    // Soft-register this PC and attach the signed-in candidate for Manager occupancy.
    if let Some(device_id) = body
        .device_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if let Err(err) = register_workstation(
            &state.pool,
            device_id,
            body.display_name.clone(),
            Some(addr.ip().to_string()),
            body.client_version.clone(),
        )
        .await
        {
            tracing::warn!(error = %err, device_id, "login: workstation register failed");
        }
        let sole_package = if eligible.len() == 1 {
            Some(eligible[0].0.package_id.as_str())
        } else {
            None
        };
        if let Err(err) = set_workstation_occupancy(
            &state.pool,
            device_id,
            &primary.candidate_number,
            &primary.candidate_name,
            sole_package,
        )
        .await
        {
            tracing::warn!(error = %err, device_id, "login: occupancy update failed");
        }
        state.ops_hub.publish(json!({
            "type": "workstation.occupancy",
            "action": "login",
            "device_id": device_id,
            "candidate_number": primary.candidate_number,
            "candidate_name": primary.candidate_name,
            "package_id": sole_package,
        }));
    }

    Ok(Json(json!({
        "data": {
            "centre_name": centre_name,
            "candidate_number": primary.candidate_number,
            "candidate_name": primary.candidate_name,
            "profile": profile,
            "device_id": body.device_id,
            "exams": exams,
            "centre_config": centre_config,
        }
    })))
}

fn candidate_profile_json(cand: &crate::ops::ExamCandidate, meta: &Value) -> Value {
    let first_name = meta
        .get("first_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    let last_name = meta
        .get("last_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    let other_names = meta
        .get("other_names")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    let programme = meta
        .get("programme_code")
        .or_else(|| meta.get("programme"))
        .and_then(|v| v.as_str())
        .or_else(|| cand.programme.as_deref())
        .unwrap_or("");
    let level = meta
        .get("level_code")
        .or_else(|| meta.get("level"))
        .and_then(|v| v.as_str())
        .or_else(|| cand.level.as_deref())
        .unwrap_or("");
    let photo_url = meta
        .get("photo_url")
        .or_else(|| meta.get("photo"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty());
    json!({
        "candidate_number": cand.candidate_number,
        "candidate_name": cand.candidate_name,
        "first_name": first_name,
        "last_name": last_name,
        "other_names": other_names,
        "programme": programme,
        "level": level,
        "photo_url": photo_url,
        "registration_status": cand.registration_status,
    })
}

#[derive(Debug, Deserialize)]
pub struct ExamsQuery {
    pub candidate_number: String,
}

pub async fn exams(
    State(state): State<AppState>,
    Query(q): Query<ExamsQuery>,
) -> Result<Json<Value>, OpsError> {
    let eligible = eligible_exams_for_candidate(&state.pool, &q.candidate_number)
        .await
        .map_err(OpsError::from)?;
    let mut data: Vec<Value> = Vec::with_capacity(eligible.len());
    for (exam, cand) in eligible {
        let gate = evaluate_candidate_attempt(
            &state.pool,
            &exam.package_id,
            &cand.candidate_number,
            cand.locked,
            cand.attempt_status.as_deref(),
        )
        .await
        .map_err(OpsError::from)?;
        data.push(json!({
            "package_id": exam.package_id,
            "title": exam.title,
            "version": exam.version,
            "schedule": exam.schedule,
            "readiness": exam.readiness,
            "candidate_name": cand.candidate_name,
            "attempt_status": cand.attempt_status,
            "locked": cand.locked,
            "extra_minutes": cand.extra_minutes,
            "attempt_limit": gate.attempt_limit,
            "attempts_used": gate.attempts_used,
            "can_start": gate.can_start,
            "can_resume": gate.can_resume,
            "attempts_exhausted": gate.attempts_exhausted,
        }));
    }
    Ok(Json(json!({ "data": data })))
}

#[derive(Debug, Deserialize)]
pub struct StartBody {
    pub candidate_number: String,
    pub device_id: Option<String>,
}

pub async fn start_exam(
    State(state): State<AppState>,
    Path(package_id): Path<String>,
    Json(body): Json<StartBody>,
) -> Result<Json<Value>, OpsError> {
    let number = body.candidate_number.trim();
    if number.is_empty() {
        return Err(OpsError::msg(
            StatusCode::BAD_REQUEST,
            "candidate_required",
            "Candidate number is required.",
        ));
    }
    let Some(cand) = find_roster_candidate(&state.pool, &package_id, number)
        .await
        .map_err(OpsError::from)?
    else {
        return Err(OpsError::msg(
            StatusCode::FORBIDDEN,
            "not_eligible",
            "Candidate is not on this examination roster.",
        ));
    };
    if cand.locked {
        return Err(OpsError::msg(
            StatusCode::FORBIDDEN,
            "seat_locked",
            "This seat is locked. Ask an invigilator to unlock.",
        ));
    }
    let gate = evaluate_candidate_attempt(
        &state.pool,
        &package_id,
        number,
        cand.locked,
        cand.attempt_status.as_deref(),
    )
    .await
    .map_err(OpsError::from)?;
    if !gate.can_start {
        let message = if gate.attempts_exhausted {
            format!(
                "This examination allows {} attempt(s). Your attempt is already complete.",
                gate.attempt_limit
            )
        } else if gate.locked {
            "This seat is locked. Ask an invigilator to unlock.".to_string()
        } else {
            "You cannot start this examination right now.".to_string()
        };
        return Err(OpsError::msg(
            StatusCode::FORBIDDEN,
            if gate.attempts_exhausted {
                "attempts_exhausted"
            } else {
                "cannot_start"
            },
            message,
        ));
    }
    let paper = load_candidate_paper(&state.pool, &package_id, number)
        .await
        .map_err(OpsError::from)?;
    let session = ensure_live_candidate_session(&state.pool, &package_id, number)
        .await
        .map_err(OpsError::from)?;
    let saved = latest_candidate_answers(&state.pool, &package_id, number)
        .await
        .map_err(OpsError::from)?;
    let centre_config = centre_config_for_candidate(&state.pool)
        .await
        .map_err(OpsError::from)?;
    if let Some(device_id) = body
        .device_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let _ = set_workstation_occupancy(
            &state.pool,
            device_id,
            &cand.candidate_number,
            &cand.candidate_name,
            Some(package_id.as_str()),
        )
        .await;
    }
    state.ops_hub.publish(json!({
        "type": "candidate.session",
        "action": "start",
        "session": session,
        "device_id": body.device_id,
    }));
    Ok(Json(json!({
        "data": {
            "session": session,
            "candidate": {
                "candidate_number": cand.candidate_number,
                "candidate_name": cand.candidate_name,
                "extra_minutes": cand.extra_minutes,
            },
            "paper": paper,
            "saved_answers": saved,
            "centre_config": centre_config,
        }
    })))
}

#[derive(Debug, Deserialize)]
pub struct AnswersBody {
    pub candidate_number: String,
    pub client_event_id: Option<String>,
    pub answers: Value,
    pub marked_for_review: Option<Value>,
}

pub async fn save_answers(
    State(state): State<AppState>,
    Path(package_id): Path<String>,
    Json(body): Json<AnswersBody>,
) -> Result<Json<Value>, OpsError> {
    let number = body.candidate_number.trim();
    if number.is_empty() {
        return Err(OpsError::msg(
            StatusCode::BAD_REQUEST,
            "candidate_required",
            "Candidate number is required.",
        ));
    }
    let payload = json!({
        "answers": body.answers,
        "marked_for_review": body.marked_for_review.clone().unwrap_or(json!([])),
        "saved_at": chrono::Utc::now().to_rfc3339(),
    });
    let id = persist_candidate_answers(
        &state.pool,
        &package_id,
        number,
        "answers",
        body.client_event_id.as_deref(),
        payload.clone(),
    )
    .await
    .map_err(OpsError::from)?;

    // Best-effort outbound for Master push (Phase 12).
    let _ = enqueue_answer_outbound(&state, &package_id, number, "answers", &payload).await;

    Ok(Json(json!({ "data": { "id": id, "accepted": true } })))
}

#[derive(Debug, Deserialize)]
pub struct SubmitBody {
    pub candidate_number: String,
    pub client_event_id: Option<String>,
    pub answers: Option<Value>,
    pub marked_for_review: Option<Value>,
    pub device_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LogoutBody {
    pub device_id: String,
}

/// Clear live occupancy when the Candidate Client returns to the login screen.
pub async fn logout(
    State(state): State<AppState>,
    Json(body): Json<LogoutBody>,
) -> Result<Json<Value>, OpsError> {
    let device_id = body.device_id.trim();
    if device_id.is_empty() {
        return Err(OpsError::msg(
            StatusCode::BAD_REQUEST,
            "device_required",
            "Device id is required.",
        ));
    }
    clear_workstation_occupancy(&state.pool, device_id)
        .await
        .map_err(OpsError::from)?;
    state.ops_hub.publish(json!({
        "type": "workstation.occupancy",
        "action": "logout",
        "device_id": device_id,
    }));
    Ok(Json(json!({ "data": { "cleared": true } })))
}

pub async fn submit_exam(
    State(state): State<AppState>,
    Path(package_id): Path<String>,
    Json(body): Json<SubmitBody>,
) -> Result<Json<Value>, OpsError> {
    let number = body.candidate_number.trim();
    if number.is_empty() {
        return Err(OpsError::msg(
            StatusCode::BAD_REQUEST,
            "candidate_required",
            "Candidate number is required.",
        ));
    }
    let answers = body.answers.unwrap_or(json!({}));
    let payload = json!({
        "answers": answers,
        "marked_for_review": body.marked_for_review.clone().unwrap_or(json!([])),
        "submitted_at": chrono::Utc::now().to_rfc3339(),
    });
    let id = persist_candidate_answers(
        &state.pool,
        &package_id,
        number,
        "submit",
        body.client_event_id.as_deref(),
        payload.clone(),
    )
    .await
    .map_err(OpsError::from)?;

    // Answers are already durable. Treat missing / already-complete sessions as soft success
    // so a second submit or a missing live row does not reject the submission.
    let session = match apply_candidate_session_action(
        &state.pool,
        &package_id,
        number,
        CandidateSessionAction::Submit,
        None,
        Some("candidate_submit"),
    )
    .await
    {
        Ok(s) => Some(s),
        Err(err) => {
            let msg = err.to_string();
            let soft = msg.contains("No active attempt")
                || msg.contains("not in a live attempt");
            if soft {
                tracing::warn!(
                    package_id = %package_id,
                    candidate = %number,
                    error = %msg,
                    "submit: answers persisted; session submit soft-failed"
                );
                None
            } else {
                return Err(OpsError::from(err));
            }
        }
    };

    let _ = enqueue_answer_outbound(&state, &package_id, number, "submission", &payload).await;
    if let Some(device_id) = body
        .device_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let _ = clear_workstation_occupancy(&state.pool, device_id).await;
    }
    state.ops_hub.publish(json!({
        "type": "candidate.session",
        "action": "submit",
        "session": session,
        "device_id": body.device_id,
    }));

    Ok(Json(json!({
        "data": {
            "id": id,
            "accepted": true,
            "session": session,
        }
    })))
}

async fn enqueue_answer_outbound(
    state: &AppState,
    package_id: &str,
    candidate_number: &str,
    entity_type: &str,
    payload: &Value,
) -> anyhow::Result<()> {
    use crate::sync_store::PgSyncStore;
    use centre_sync::{enqueue_centre_event, OutboundStatus, SyncStore};
    use chrono::Utc;

    let mut store = PgSyncStore::new(state.pool.clone(), state.sync_data_dir.clone().into());
    let envelope = json!({
        "exam_id": package_id,
        "package_id": package_id,
        "candidate_number": candidate_number,
        "payload": payload,
    });

    // Coalesce: one pending row per (entity, exam, candidate) so autosaves do not
    // inflate the outbound queue (and the Manager "To send" count).
    let existing = store.list_outbound_all().await.unwrap_or_default();
    if let Some(mut rec) = existing.into_iter().find(|r| {
        r.status == OutboundStatus::Pending
            && r.entity_type == entity_type
            && r.payload.get("package_id").and_then(|v| v.as_str()) == Some(package_id)
            && r.payload
                .get("candidate_number")
                .and_then(|v| v.as_str())
                .map(|n| n.eq_ignore_ascii_case(candidate_number))
                .unwrap_or(false)
    }) {
        rec.payload = envelope;
        rec.updated_at = Utc::now().to_rfc3339();
        rec.last_error = None;
        store.upsert_outbound(&rec).await?;
        return Ok(());
    }

    let _ = enqueue_centre_event(&mut store, entity_type, envelope).await?;
    Ok(())
}

#[derive(Debug, Deserialize)]
pub struct AttendanceBody {
    pub candidate_number: String,
    pub candidate_name: Option<String>,
    /// `ok` | `unavailable` | `captured` | `failed`
    pub camera_status: Option<String>,
    /// Optional data-URL or raw base64 JPEG/WebP of the start-of-exam still.
    pub photo_base64: Option<String>,
    pub photo_content_type: Option<String>,
}

/// Phase 15-lite: webcam attendance check-in from the Candidate Client (no admin token).
pub async fn record_attendance(
    State(state): State<AppState>,
    Path(package_id): Path<String>,
    Json(body): Json<AttendanceBody>,
) -> Result<Json<Value>, OpsError> {
    let number = body.candidate_number.trim();
    if number.is_empty() {
        return Err(OpsError::msg(
            StatusCode::BAD_REQUEST,
            "candidate_required",
            "Candidate number is required.",
        ));
    }
    let Some(cand) = find_roster_candidate(&state.pool, &package_id, number)
        .await
        .map_err(OpsError::from)?
    else {
        return Err(OpsError::msg(
            StatusCode::FORBIDDEN,
            "not_eligible",
            "Candidate is not on this examination roster.",
        ));
    };

    let camera_status = body
        .camera_status
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("not_checked");

    let evidence_uri = match persist_attendance_photo(
        &state.centre_data_dir,
        &package_id,
        number,
        body.photo_base64.as_deref(),
        body.photo_content_type.as_deref(),
    ) {
        Ok(uri) => uri,
        Err(e) => {
            tracing::warn!(error = %e, "attendance photo persist failed");
            None
        }
    };

    let name = body
        .candidate_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(cand.candidate_name.as_str());

    let rec = match check_in(
        &state.pool,
        &package_id,
        number,
        name,
        "webcam",
        Some(camera_status),
        Some("not_checked"),
        evidence_uri.as_deref(),
    )
    .await
    {
        Ok(rec) => rec,
        Err(e) if e.to_string().contains("already_checked_in") => {
            if let Some(updated) = update_attendance_camera(
                &state.pool,
                &package_id,
                number,
                camera_status,
                evidence_uri.as_deref(),
            )
            .await
            .map_err(OpsError::from)?
            {
                updated
            } else if let Some(existing) =
                find_attendance(&state.pool, &package_id, number)
                    .await
                    .map_err(OpsError::from)?
            {
                existing
            } else {
                return Err(OpsError::msg(
                    StatusCode::CONFLICT,
                    "already_checked_in",
                    "This candidate is already checked in for that exam.",
                ));
            }
        }
        Err(e) => return Err(OpsError::from(e)),
    };

    let _ = enqueue_attendance_outbound_candidate(&state, &rec).await;
    state.ops_hub.publish(json!({
        "type": "attendance.created",
        "attendance": rec,
    }));

    Ok(Json(json!({ "data": rec })))
}

fn persist_attendance_photo(
    centre_data_dir: &str,
    package_id: &str,
    candidate_number: &str,
    photo_base64: Option<&str>,
    content_type: Option<&str>,
) -> anyhow::Result<Option<String>> {
    let Some(raw) = photo_base64.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let (ctype, b64) = if let Some(rest) = raw.strip_prefix("data:") {
        let (meta, data) = rest
            .split_once(',')
            .ok_or_else(|| anyhow::anyhow!("invalid data URL"))?;
        let mime = meta.split(';').next().unwrap_or("image/jpeg");
        (mime.to_string(), data)
    } else {
        (
            content_type
                .unwrap_or("image/jpeg")
                .trim()
                .to_string(),
            raw,
        )
    };
    let bytes = {
        use base64::Engine;
        base64::engine::general_purpose::STANDARD
            .decode(b64.trim())
            .map_err(|e| anyhow::anyhow!("invalid photo base64: {e}"))?
    };
    if bytes.is_empty() {
        return Ok(None);
    }
    // Soft cap ~1.5 MB to keep centre disk / sync payloads reasonable.
    if bytes.len() > 1_500_000 {
        anyhow::bail!("photo too large");
    }
    let ext = if ctype.contains("png") {
        "png"
    } else if ctype.contains("webp") {
        "webp"
    } else {
        "jpg"
    };
    let safe_cand: String = candidate_number
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let dir = std::path::Path::new(centre_data_dir)
        .join("attendance")
        .join(package_id);
    std::fs::create_dir_all(&dir)?;
    let file_name = format!(
        "{}_{}.{}",
        safe_cand,
        uuid::Uuid::new_v4(),
        ext
    );
    let path = dir.join(&file_name);
    std::fs::write(&path, &bytes)?;
    Ok(Some(path.to_string_lossy().to_string()))
}

async fn enqueue_attendance_outbound_candidate(
    state: &AppState,
    rec: &crate::ops::AttendanceRecord,
) -> anyhow::Result<()> {
    use crate::sync_store::PgSyncStore;
    use centre_sync::enqueue_centre_event;
    let mut store = PgSyncStore::new(state.pool.clone(), state.sync_data_dir.clone().into());
    let _ = enqueue_centre_event(
        &mut store,
        "attendance",
        json!({
            "id": rec.id,
            "exam_id": rec.exam_id,
            "candidate_number": rec.candidate_number,
            "candidate_name": rec.candidate_name,
            "checked_in_at": rec.checked_in_at,
            "method": rec.method,
            "camera_status": rec.camera_status,
        }),
    )
    .await?;
    Ok(())
}

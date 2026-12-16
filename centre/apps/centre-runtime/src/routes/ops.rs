use std::net::SocketAddr;

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        ConnectInfo, Path, Query, State,
    },
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use centre_auth::AdminAuth;
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::ops::{
    apply_candidate_session_action, assign_workstation, attendance_today_count,
    candidates_writing_count, check_in, completed_today_count, create_incident, diagnose_hardware,
    ensure_live_candidate_session, heartbeat_workstation, join_token_ok, list_active_exams,
    list_attendance, list_exam_candidates, list_exams, list_hardware, list_incidents,
    list_workstations, open_incidents_count, register_hardware, register_workstation,
    resolve_incident, set_exam_readiness, sync_exams_from_packages, CandidateSessionAction,
};
use crate::state::AppState;

fn ops_err(status: StatusCode, code: &str, message: impl Into<String>) -> axum::response::Response {
    (
        status,
        Json(cbt_common::error::ApiErrorBody::new(code, message.into())),
    )
        .into_response()
}

pub async fn exams_list(
    _auth: AdminAuth,
    State(state): State<AppState>,
) -> Result<Json<Value>, OpsError> {
    let data = list_exams(&state.pool).await.map_err(OpsError::from)?;
    Ok(Json(json!({ "data": data })))
}

#[derive(Debug, Deserialize)]
pub struct ReadinessBody {
    pub readiness: String,
}

pub async fn exam_readiness(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<ReadinessBody>,
) -> Result<Json<Value>, OpsError> {
    let exam = set_exam_readiness(&state.pool, &id, &body.readiness)
        .await
        .map_err(OpsError::from)?;
    state.ops_hub.publish(json!({
        "type": "exam.readiness",
        "exam": exam,
    }));
    Ok(Json(json!({ "data": exam })))
}

pub async fn exam_candidates(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, OpsError> {
    let data = list_exam_candidates(&state.pool, &id)
        .await
        .map_err(OpsError::from)?;
    Ok(Json(json!({
        "data": data,
        "count": data.len(),
    })))
}

#[derive(Debug, Deserialize)]
pub struct CandidateActionBody {
    pub candidate_number: String,
    pub action: String,
    pub extra_minutes: Option<i32>,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CandidateStartBody {
    pub candidate_number: String,
}

pub async fn exam_candidate_action(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Path(exam_id): Path<String>,
    Json(body): Json<CandidateActionBody>,
) -> Result<Json<Value>, OpsError> {
    let candidate_number = body.candidate_number.trim();
    if candidate_number.is_empty() {
        return Err(OpsError::msg(
            StatusCode::BAD_REQUEST,
            "candidate_required",
            "Candidate number is required.",
        ));
    }
    let action = CandidateSessionAction::parse(&body.action).ok_or_else(|| {
        OpsError::msg(
            StatusCode::BAD_REQUEST,
            "invalid_action",
            "Action must be end, restart, adjust_time, or unlock.",
        )
    })?;
    let session = apply_candidate_session_action(
        &state.pool,
        &exam_id,
        candidate_number,
        action,
        body.extra_minutes,
        body.note.as_deref(),
    )
    .await
    .map_err(OpsError::from)?;
    state.ops_hub.publish(json!({
        "type": "candidate.session",
        "action": action.as_str(),
        "session": session,
    }));
    Ok(Json(json!({ "data": session })))
}

/// Helper for Manager/testing; Candidate Client uses `/v1/candidate/exams/{id}/start`.
pub async fn exam_candidate_start(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Path(exam_id): Path<String>,
    Json(body): Json<CandidateStartBody>,
) -> Result<Json<Value>, OpsError> {
    let candidate_number = body.candidate_number.trim();
    if candidate_number.is_empty() {
        return Err(OpsError::msg(
            StatusCode::BAD_REQUEST,
            "candidate_required",
            "Candidate number is required.",
        ));
    }
    let session = ensure_live_candidate_session(&state.pool, &exam_id, candidate_number)
        .await
        .map_err(OpsError::from)?;
    state.ops_hub.publish(json!({
        "type": "candidate.session",
        "action": "start",
        "session": session,
    }));
    Ok(Json(json!({ "data": session })))
}

pub async fn workstations_list(
    _auth: AdminAuth,
    State(state): State<AppState>,
) -> Result<Json<Value>, OpsError> {
    let data = list_workstations(&state.pool)
        .await
        .map_err(OpsError::from)?;
    Ok(Json(json!({ "data": data })))
}

#[derive(Debug, Deserialize)]
pub struct AssignBody {
    pub exam_id: Option<String>,
}

pub async fn workstation_assign(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<AssignBody>,
) -> Result<Json<Value>, OpsError> {
    let ws = assign_workstation(&state.pool, id, body.exam_id)
        .await
        .map_err(OpsError::from)?;
    state.ops_hub.publish(json!({
        "type": "workstation.updated",
        "workstation": ws,
    }));
    Ok(Json(json!({ "data": ws })))
}

#[derive(Debug, Deserialize)]
pub struct AttendanceQuery {
    pub exam_id: Option<String>,
}

pub async fn attendance_list(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Query(q): Query<AttendanceQuery>,
) -> Result<Json<Value>, OpsError> {
    let data = list_attendance(&state.pool, q.exam_id.as_deref())
        .await
        .map_err(OpsError::from)?;
    let today = attendance_today_count(&state.pool)
        .await
        .map_err(OpsError::from)?;
    Ok(Json(json!({ "data": data, "today_count": today })))
}

#[derive(Debug, Deserialize)]
pub struct CheckInBody {
    pub exam_id: String,
    pub candidate_number: String,
    pub candidate_name: Option<String>,
    pub method: Option<String>,
    pub camera_status: Option<String>,
    pub fingerprint_status: Option<String>,
    pub evidence_uri: Option<String>,
}

pub async fn attendance_check_in(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Json(body): Json<CheckInBody>,
) -> Result<Json<Value>, OpsError> {
    if body.exam_id.trim().is_empty() || body.candidate_number.trim().is_empty() {
        return Err(OpsError::msg(
            StatusCode::BAD_REQUEST,
            "missing_fields",
            "Exam and candidate number are required.",
        ));
    }
    match check_in(
        &state.pool,
        &body.exam_id,
        body.candidate_number.trim(),
        body.candidate_name.as_deref().unwrap_or("").trim(),
        body.method.as_deref().unwrap_or("manual"),
        body.camera_status.as_deref(),
        body.fingerprint_status.as_deref(),
        body.evidence_uri.as_deref(),
    )
    .await
    {
        Ok(rec) => {
            // Enqueue for Master sync when online (best-effort).
            let _ = enqueue_attendance_outbound(&state, &rec).await;
            state.ops_hub.publish(json!({
                "type": "attendance.created",
                "attendance": rec,
            }));
            Ok(Json(json!({ "data": rec })))
        }
        Err(e) if e.to_string().contains("already_checked_in") => Err(OpsError::msg(
            StatusCode::CONFLICT,
            "already_checked_in",
            "This candidate is already checked in for that exam.",
        )),
        Err(e) => Err(OpsError::from(e)),
    }
}

async fn enqueue_attendance_outbound(
    state: &AppState,
    rec: &crate::ops::AttendanceRecord,
) -> anyhow::Result<()> {
    use crate::sync_store::CentreSyncStore;
    use centre_sync::enqueue_centre_event;
    let mut store = CentreSyncStore::new(state.pool.clone(), state.sync_data_dir.clone().into());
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
        }),
    )
    .await?;
    Ok(())
}

pub async fn hardware_list(
    _auth: AdminAuth,
    State(state): State<AppState>,
) -> Result<Json<Value>, OpsError> {
    let data = list_hardware(&state.pool).await.map_err(OpsError::from)?;
    Ok(Json(json!({ "data": data })))
}

#[derive(Debug, Deserialize)]
pub struct HardwareBody {
    pub kind: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub driver_version: Option<String>,
    pub workstation_id: Option<Uuid>,
}

pub async fn hardware_register(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Json(body): Json<HardwareBody>,
) -> Result<Json<Value>, OpsError> {
    let data = register_hardware(
        &state.pool,
        &body.kind,
        body.manufacturer,
        body.model,
        body.driver_version,
        body.workstation_id,
    )
    .await
    .map_err(OpsError::from)?;
    Ok(Json(json!({ "data": data })))
}

#[derive(Debug, Deserialize)]
pub struct DiagnoseBody {
    pub status: Option<String>,
}

pub async fn hardware_diagnose(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<DiagnoseBody>,
) -> Result<Json<Value>, OpsError> {
    let status = body.status.unwrap_or_else(|| "ok".into());
    let data = diagnose_hardware(&state.pool, id, &status)
        .await
        .map_err(OpsError::from)?;
    Ok(Json(json!({ "data": data })))
}

pub async fn ops_overview(
    _auth: AdminAuth,
    State(state): State<AppState>,
) -> Result<Json<Value>, OpsError> {
    let _ = sync_exams_from_packages(&state.pool).await;
    let workstations = list_workstations(&state.pool)
        .await
        .map_err(OpsError::from)?;
    let online = workstations.iter().filter(|w| w.status == "online").count();
    let exams = list_exams(&state.pool).await.map_err(OpsError::from)?;
    let today = attendance_today_count(&state.pool)
        .await
        .map_err(OpsError::from)?;
    let open_incidents = open_incidents_count(&state.pool)
        .await
        .map_err(OpsError::from)?;
    let candidates_writing = candidates_writing_count(&state.pool)
        .await
        .map_err(OpsError::from)?;
    let completed_today = completed_today_count(&state.pool)
        .await
        .map_err(OpsError::from)?;
    Ok(Json(json!({
        "online_workstations": online,
        "workstations_total": workstations.len(),
        "exams": exams.len(),
        "attendance_today": today,
        "open_incidents": open_incidents,
        "candidates_writing": candidates_writing,
        "completed_today": completed_today,
    })))
}

#[derive(Debug, Deserialize)]
pub struct IncidentsQuery {
    pub exam_id: Option<String>,
    pub package_id: Option<String>,
    pub status: Option<String>,
}

pub async fn incidents_list(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Query(q): Query<IncidentsQuery>,
) -> Result<Json<Value>, OpsError> {
    let package_id = q
        .exam_id
        .as_deref()
        .or(q.package_id.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let status = q.status.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let data = list_incidents(&state.pool, package_id, status)
        .await
        .map_err(OpsError::from)?;
    Ok(Json(json!({ "data": data, "count": data.len() })))
}

#[derive(Debug, Deserialize)]
pub struct CreateIncidentBody {
    pub exam_id: Option<String>,
    pub package_id: Option<String>,
    pub category: String,
    pub description: Option<String>,
    pub candidate_number: Option<String>,
    pub workstation_id: Option<Uuid>,
    pub evidence_uri: Option<String>,
    pub recorded_by: Option<String>,
}

pub async fn incidents_create(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Json(body): Json<CreateIncidentBody>,
) -> Result<Json<Value>, OpsError> {
    let package_id = body
        .exam_id
        .as_deref()
        .or(body.package_id.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            OpsError::msg(
                StatusCode::BAD_REQUEST,
                "missing_fields",
                "Exam (package_id) is required.",
            )
        })?;
    let category = body.category.trim();
    if category.is_empty() {
        return Err(OpsError::msg(
            StatusCode::BAD_REQUEST,
            "missing_fields",
            "Incident category is required.",
        ));
    }
    let rec = create_incident(
        &state.pool,
        package_id,
        category,
        body.description.as_deref(),
        body.candidate_number.as_deref(),
        body.workstation_id,
        body.evidence_uri.as_deref(),
        body.recorded_by.as_deref(),
    )
    .await
    .map_err(OpsError::from)?;
    state.ops_hub.publish(json!({
        "type": "incident.created",
        "incident": rec,
    }));
    Ok(Json(json!({ "data": rec })))
}

#[derive(Debug, Deserialize)]
pub struct ResolveIncidentBody {
    pub resolution_notes: Option<String>,
    pub resolved_by: Option<String>,
}

pub async fn incidents_resolve(
    _auth: AdminAuth,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<ResolveIncidentBody>,
) -> Result<Json<Value>, OpsError> {
    match resolve_incident(
        &state.pool,
        id,
        body.resolution_notes.as_deref(),
        body.resolved_by.as_deref(),
    )
    .await
    {
        Ok(rec) => {
            state.ops_hub.publish(json!({
                "type": "incident.resolved",
                "incident": rec,
            }));
            Ok(Json(json!({ "data": rec })))
        }
        Err(e) if e.to_string().contains("incident_not_found") => Err(OpsError::msg(
            StatusCode::NOT_FOUND,
            "incident_not_found",
            "Incident not found.",
        )),
        Err(e) => Err(OpsError::from(e)),
    }
}

// —— Public LAN ——

#[derive(Debug, Deserialize)]
pub struct JoinBody {
    pub join_token: String,
    pub device_id: String,
    pub display_name: Option<String>,
    pub ip: Option<String>,
    pub client_version: Option<String>,
    pub health: Option<Value>,
}

fn peer_ip(addr: SocketAddr, reported: Option<String>) -> Option<String> {
    reported
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| Some(addr.ip().to_string()))
}

pub async fn workstation_register(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(body): Json<JoinBody>,
) -> Result<Json<Value>, OpsError> {
    if !join_token_ok(&body.join_token, &state.workstation_join_secret) {
        return Err(OpsError::msg(
            StatusCode::UNAUTHORIZED,
            "invalid_join_token",
            "Invalid centre join token.",
        ));
    }
    let ws = register_workstation(
        &state.pool,
        &body.device_id,
        body.display_name,
        peer_ip(addr, body.ip),
        body.client_version,
    )
    .await
    .map_err(OpsError::from)?;
    state.ops_hub.publish(json!({
        "type": "workstation.updated",
        "workstation": ws,
    }));
    Ok(Json(json!({ "data": ws })))
}

pub async fn workstation_heartbeat(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(body): Json<JoinBody>,
) -> Result<Json<Value>, OpsError> {
    if !join_token_ok(&body.join_token, &state.workstation_join_secret) {
        return Err(OpsError::msg(
            StatusCode::UNAUTHORIZED,
            "invalid_join_token",
            "Invalid centre join token.",
        ));
    }
    let ws = heartbeat_workstation(
        &state.pool,
        &body.device_id,
        peer_ip(addr, body.ip),
        body.client_version,
        body.health,
    )
    .await
    .map_err(OpsError::from)?;
    state.ops_hub.publish(json!({
        "type": "workstation.updated",
        "workstation": ws,
    }));
    Ok(Json(json!({ "data": ws })))
}

pub async fn exams_active(State(state): State<AppState>) -> Result<Json<Value>, OpsError> {
    let data = list_active_exams(&state.pool)
        .await
        .map_err(OpsError::from)?;
    Ok(Json(json!({ "data": data })))
}

pub async fn ws_ops(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws(socket, state))
}

async fn handle_ws(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.ops_hub.subscribe();

    let send_task = tokio::spawn(async move {
        while let Ok(event) = rx.recv().await {
            let text = serde_json::to_string(&event).unwrap_or_else(|_| "{}".into());
            if sender.send(Message::Text(text.into())).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(msg)) = receiver.next().await {
        if matches!(msg, Message::Close(_)) {
            break;
        }
    }
    send_task.abort();
}

pub struct OpsError {
    status: StatusCode,
    code: String,
    message: String,
}

impl OpsError {
    pub fn msg(status: StatusCode, code: &str, message: impl Into<String>) -> Self {
        Self {
            status,
            code: code.into(),
            message: message.into(),
        }
    }
}

impl From<anyhow::Error> for OpsError {
    fn from(value: anyhow::Error) -> Self {
        Self::msg(StatusCode::BAD_REQUEST, "ops_error", value.to_string())
    }
}

impl IntoResponse for OpsError {
    fn into_response(self) -> axum::response::Response {
        ops_err(self.status, &self.code, self.message)
    }
}

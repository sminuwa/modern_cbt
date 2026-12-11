use axum::{extract::State, Json};
use centre_auth::AdminAuth;
use centre_core::{
    apply_intent, build_diagnostics, build_firewall_plan, list_interfaces, load_applied_plan,
    qr_payload, save_applied_plan, validate_intent, AppliedNetworkPlan, FirewallPlan,
    NetworkDiagnostics, NetworkIntent, NetworkInterface, NetworkValidation, DISCOVERY_UDP_PORT,
};
use serde::{Deserialize, Serialize};

use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct InterfacesResponse {
    pub data: Vec<NetworkInterface>,
}

pub async fn interfaces(
    _auth: AdminAuth,
    State(_state): State<AppState>,
) -> Result<Json<InterfacesResponse>, NetworkError> {
    let data = list_interfaces().map_err(NetworkError::from)?;
    Ok(Json(InterfacesResponse { data }))
}

pub async fn diagnostics(
    _auth: AdminAuth,
    State(state): State<AppState>,
) -> Result<Json<NetworkDiagnostics>, NetworkError> {
    let data = build_diagnostics(&state.bind).map_err(NetworkError::from)?;
    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
pub struct ValidateBody {
    pub intent: NetworkIntent,
}

pub async fn validate(
    _auth: AdminAuth,
    Json(body): Json<ValidateBody>,
) -> Json<NetworkValidation> {
    Json(validate_intent(&body.intent))
}

#[derive(Debug, Deserialize)]
pub struct ApplyBody {
    pub intent: NetworkIntent,
    pub confirmation_token: String,
}

pub async fn apply(
    _auth: AdminAuth,
    Json(body): Json<ApplyBody>,
) -> Result<Json<AppliedNetworkPlan>, NetworkError> {
    let mut intent = body.intent;
    intent.confirm = true;
    let plan = apply_intent(intent, &body.confirmation_token).map_err(NetworkError::from)?;
    save_applied_plan(&plan).map_err(NetworkError::from)?;
    Ok(Json(plan))
}

pub async fn current_plan(
    _auth: AdminAuth,
) -> Result<Json<Option<AppliedNetworkPlan>>, NetworkError> {
    Ok(Json(load_applied_plan().map_err(NetworkError::from)?))
}

pub async fn firewall(
    _auth: AdminAuth,
    State(state): State<AppState>,
) -> Json<FirewallPlan> {
    Json(build_firewall_plan(state.port, state.discovery_udp_port))
}

#[derive(Debug, Serialize)]
pub struct DiscoveryAdminView {
    pub beacon: centre_core::DiscoveryBeacon,
    pub qr_payload: String,
    pub udp_port: u16,
    pub probe: &'static str,
    pub manual_url: String,
    pub note: String,
}

pub async fn discovery_admin(
    _auth: AdminAuth,
    State(state): State<AppState>,
) -> Json<DiscoveryAdminView> {
    let beacon = state.discovery_beacon().await;
    let qr = qr_payload(&beacon);
    let manual_url = format!("http://{}:{}", beacon.api_host, beacon.api_port);
    Json(DiscoveryAdminView {
        beacon,
        qr_payload: qr,
        udp_port: state.discovery_udp_port,
        probe: centre_core::DISCOVERY_PROBE,
        manual_url,
        note: "Workstations must verify identity_fingerprint before trusting a LAN server.".into(),
    })
}

/// Public (non-admin) discovery document for manual / QR join flows.
pub async fn discovery_public(State(state): State<AppState>) -> Json<centre_core::DiscoveryBeacon> {
    Json(state.discovery_beacon().await)
}

#[derive(Debug)]
pub struct NetworkError(anyhow::Error);

impl From<anyhow::Error> for NetworkError {
    fn from(value: anyhow::Error) -> Self {
        Self(value)
    }
}

impl axum::response::IntoResponse for NetworkError {
    fn into_response(self) -> axum::response::Response {
        (
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
            Json(cbt_common::error::ApiErrorBody::new(
                "network_error",
                self.0.to_string(),
            )),
        )
            .into_response()
    }
}

#[allow(dead_code)]
fn _port_const() -> u16 {
    DISCOVERY_UDP_PORT
}

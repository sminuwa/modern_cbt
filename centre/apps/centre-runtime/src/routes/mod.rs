mod admin;
mod backup;
mod candidate;
mod health;
mod network;
mod ops;
mod sync;
mod updates;

use axum::{
    middleware::from_fn,
    routing::{get, post},
    Router,
};
use tower_http::trace::TraceLayer;

use crate::state::AppState;

pub fn build_router(state: AppState) -> Router {
    let public = Router::new()
        .route("/", get(health::landing))
        .route("/health", get(health::liveness))
        .route("/v1/health", get(health::liveness))
        .route("/v1/status", get(health::status))
        .route("/v1/ready", get(health::ready))
        .route("/v1/discovery", get(network::discovery_public))
        .route("/status", get(health::status))
        .route("/discovery", get(network::discovery_public))
        .route("/v1/updates/{app}", get(updates::check))
        .route("/v1/updates/{app}/tauri", get(updates::tauri_check))
        .route("/v1/workstations/register", post(ops::workstation_register))
        .route(
            "/v1/workstations/heartbeat",
            post(ops::workstation_heartbeat),
        )
        .route("/v1/exams/active", get(ops::exams_active))
        .route("/v1/candidate/login", post(candidate::login))
        .route("/v1/candidate/logout", post(candidate::logout))
        .route("/v1/candidate/exams", get(candidate::exams))
        .route(
            "/v1/candidate/exams/{id}/start",
            post(candidate::start_exam),
        )
        .route(
            "/v1/candidate/exams/{id}/answers",
            post(candidate::save_answers),
        )
        .route(
            "/v1/candidate/exams/{id}/submit",
            post(candidate::submit_exam),
        )
        .route(
            "/v1/candidate/exams/{id}/attendance",
            post(candidate::record_attendance),
        )
        .route("/v1/ws/ops", get(ops::ws_ops));

    let admin = Router::new()
        .route("/v1/admin/runtime", get(admin::runtime_overview))
        .route("/admin/runtime", get(admin::runtime_overview))
        .route("/v1/admin/runtime/restart", post(admin::runtime_restart))
        .route(
            "/v1/admin/centre-settings",
            get(admin::centre_settings_get).put(admin::centre_settings_put),
        )
        .route("/v1/admin/network/interfaces", get(network::interfaces))
        .route("/v1/admin/network/diagnostics", get(network::diagnostics))
        .route("/v1/admin/network/validate", post(network::validate))
        .route("/v1/admin/network/apply", post(network::apply))
        .route("/v1/admin/network/plan", get(network::current_plan))
        .route("/v1/admin/network/firewall", get(network::firewall))
        .route("/v1/admin/network/discovery", get(network::discovery_admin))
        .route("/v1/admin/sync/status", get(sync::status))
        .route(
            "/v1/admin/sync/credentials",
            get(sync::credentials_get)
                .put(sync::credentials_put)
                .delete(sync::credentials_clear),
        )
        .route("/v1/admin/sync/pull", post(sync::pull))
        .route("/v1/admin/sync/push", post(sync::push))
        .route("/v1/admin/sync/packages", get(sync::packages))
        .route("/v1/admin/sync/outbound", get(sync::outbound))
        .route("/v1/admin/sync/outbound/{id}/retry", post(sync::retry))
        .route("/v1/admin/sync/history", get(sync::history))
        .route("/v1/admin/ops/overview", get(ops::ops_overview))
        .route("/v1/admin/exams", get(ops::exams_list))
        .route("/v1/admin/exams/{id}/readiness", post(ops::exam_readiness))
        .route("/v1/admin/exams/{id}/candidates", get(ops::exam_candidates))
        .route(
            "/v1/admin/exams/{id}/candidate-actions",
            post(ops::exam_candidate_action),
        )
        .route(
            "/v1/admin/exams/{id}/candidate-start",
            post(ops::exam_candidate_start),
        )
        .route("/v1/admin/workstations", get(ops::workstations_list))
        .route(
            "/v1/admin/workstations/{id}/assign",
            post(ops::workstation_assign),
        )
        .route("/v1/admin/attendance", get(ops::attendance_list))
        .route(
            "/v1/admin/attendance/check-in",
            post(ops::attendance_check_in),
        )
        .route(
            "/v1/admin/hardware",
            get(ops::hardware_list).post(ops::hardware_register),
        )
        .route(
            "/v1/admin/hardware/{id}/diagnose",
            post(ops::hardware_diagnose),
        )
        .route(
            "/v1/admin/incidents",
            get(ops::incidents_list).post(ops::incidents_create),
        )
        .route(
            "/v1/admin/incidents/{id}/resolve",
            post(ops::incidents_resolve),
        )
        .route("/v1/admin/backup/status", get(backup::status))
        .route("/v1/admin/backup", get(backup::list).post(backup::create))
        .route(
            "/v1/admin/backup/{id}",
            axum::routing::delete(backup::delete),
        )
        .route("/v1/admin/backup/{id}/restore", post(backup::restore));

    public
        .merge(admin)
        .layer(TraceLayer::new_for_http())
        .layer(from_fn(reject_non_loopback_admin))
        .with_state(state)
}

/// Soft guard: admin paths should only be reached from loopback when enabled.
/// Binding the whole server to 127.0.0.1 is the primary control; this logs/denies
/// if the peer is somehow non-loopback (e.g. misconfigured HOST=0.0.0.0).
async fn reject_non_loopback_admin(
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let path = request.uri().path().to_string();
    let is_admin = path.contains("/admin/");
    if is_admin {
        if let Some(addr) = request
            .extensions()
            .get::<axum::extract::ConnectInfo<std::net::SocketAddr>>()
            .map(|c| c.0)
        {
            if !addr.ip().is_loopback() {
                tracing::warn!(%addr, %path, "rejected non-loopback admin request");
                return axum::response::IntoResponse::into_response((
                    axum::http::StatusCode::FORBIDDEN,
                    axum::Json(cbt_common::error::ApiErrorBody::new(
                        "admin_loopback_required",
                        "Admin API is only available from localhost",
                    )),
                ));
            }
        }
    }
    next.run(request).await
}

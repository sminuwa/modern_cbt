use laravel::prelude::*;
use laravel_sanctum::authenticate;
use serde_json::json;

use crate::http::handlers::{
    academic, audit_logs, auth, candidates, centre_sync, centres, college_users, colleges,
    desktop_updates, eligibility, examinations, health, monitoring, public_applications,
    question_banks, questions, registrations, reports, results, roles,
};
use crate::models::User;

/// Routes are registered under `/api/v1` (see `api_prefix` in `app.rs`).
pub fn routes(route: &mut Router) {
    route.get("/health", health::health);
    route.get("/contract/error-example", health::contract_error);
    route.get(
        "/version",
        async || Json(json!({ "laravel": laravel::VERSION, "stack": "laravel-rust", "phase": "M5" })),
    );
    // Public — desktop apps check on launch (soft / required update policy).
    route.get("/desktop-updates/{app}", desktop_updates::show);
    route.get("/desktop-updates/{app}/tauri", desktop_updates::tauri_query);
    route.get(
        "/desktop-updates/{app}/tauri/{target}/{arch}/{current}",
        desktop_updates::tauri_path,
    );

    route.post("/auth/login", auth::login);

    // Public — institution self-registration (active college; venue secrets later).
    route.post(
        "/public/institution-applications",
        public_applications::store_institution_application,
    );

    // Phase 12 — Centre Runtime M2M sync (Basic auth via CentreServer credentials)
    route.get("/centre-sync/me", centre_sync::me);
    route.get("/centre-sync/signing-key", centre_sync::signing_key);
    route.get("/centre-sync/manifest", centre_sync::manifest);
    route.get("/centre-sync/packages/{package}", centre_sync::package_show);
    route.get(
        "/centre-sync/packages/{package}/roster",
        centre_sync::package_roster,
    );
    route.post(
        "/centre-sync/packages/{package}/ack",
        centre_sync::package_ack,
    );
    route.post("/centre-sync/events", centre_sync::events);

    route.middleware(authenticate::<User>()).group(|route| {
        route.get("/auth/me", auth::me);
        route.post("/auth/logout", auth::logout);

        route.get("/permissions", roles::permissions_catalog);
        route.get("/colleges", colleges::index);
        route.post("/colleges", colleges::store);
        route.get("/colleges/{college}", colleges::show);
        route.patch("/colleges/{college}", colleges::update);
        route.post(
            "/colleges/{college}/provision-exam-venue",
            colleges::provision_exam_venue,
        );
        route.get("/colleges/{college}/roles", roles::index);
        route.post("/colleges/{college}/roles", roles::store);
        route.patch("/colleges/{college}/roles/{role}", roles::update);
        route.get("/colleges/{college}/role-assignments", roles::assignments);
        route.get("/colleges/{college}/users", college_users::index);
        route.post("/colleges/{college}/users", college_users::store);
        route.get("/colleges/{college}/audit-logs", audit_logs::index);

        route.get("/colleges/{college}/academic", academic::overview);
        route.get("/colleges/{college}/academic/{entity}", academic::list_entity);
        route.post("/colleges/{college}/faculties", academic::store_faculty);
        route.patch("/colleges/{college}/faculties/{faculty}", academic::update_faculty);
        route.delete("/colleges/{college}/faculties/{faculty}", academic::destroy_faculty);
        route.post("/colleges/{college}/schools", academic::store_school);
        route.patch("/colleges/{college}/schools/{school}", academic::update_school);
        route.delete("/colleges/{college}/schools/{school}", academic::destroy_school);
        route.post("/colleges/{college}/departments", academic::store_department);
        route.patch(
            "/colleges/{college}/departments/{department}",
            academic::update_department,
        );
        route.delete(
            "/colleges/{college}/departments/{department}",
            academic::destroy_department,
        );
        route.post("/colleges/{college}/programmes", academic::store_programme);
        route.patch(
            "/colleges/{college}/programmes/{programme}",
            academic::update_programme,
        );
        route.delete(
            "/colleges/{college}/programmes/{programme}",
            academic::destroy_programme,
        );
        route.post("/colleges/{college}/sessions", academic::store_session);
        route.patch("/colleges/{college}/sessions/{session}", academic::update_session);
        route.delete("/colleges/{college}/sessions/{session}", academic::destroy_session);
        route.post("/colleges/{college}/semesters", academic::store_semester);
        route.patch(
            "/colleges/{college}/semesters/{semester}",
            academic::update_semester,
        );
        route.delete(
            "/colleges/{college}/semesters/{semester}",
            academic::destroy_semester,
        );
        route.post("/colleges/{college}/levels", academic::store_level);
        route.patch("/colleges/{college}/levels/{level}", academic::update_level);
        route.delete("/colleges/{college}/levels/{level}", academic::destroy_level);
        route.post("/colleges/{college}/courses", academic::store_course);
        route.patch("/colleges/{college}/courses/{course}", academic::update_course);
        route.delete("/colleges/{college}/courses/{course}", academic::destroy_course);

        route.get("/colleges/{college}/candidates", candidates::index);
        route.post("/colleges/{college}/candidates", candidates::store);
        route.get("/colleges/{college}/candidates/export", candidates::export);
        route.get(
            "/colleges/{college}/candidates/import-template",
            candidates::import_template,
        );
        route.post("/colleges/{college}/candidates/import", candidates::import);
        route.get("/colleges/{college}/candidates/{candidate}", candidates::show);
        route.patch(
            "/colleges/{college}/candidates/{candidate}",
            candidates::update,
        );
        route.delete(
            "/colleges/{college}/candidates/{candidate}",
            candidates::destroy,
        );

        route.get("/colleges/{college}/registrations", registrations::index);
        route.post("/colleges/{college}/registrations", registrations::store);
        route.post("/colleges/{college}/registrations/bulk", registrations::bulk);
        route.patch(
            "/colleges/{college}/registrations/{registration}",
            registrations::update,
        );

        route.get("/colleges/{college}/eligibility", eligibility::index);

        route.get("/colleges/{college}/question-banks", question_banks::index);
        route.post("/colleges/{college}/question-banks", question_banks::store);
        route.patch(
            "/colleges/{college}/question-banks/{bank}",
            question_banks::update,
        );
        route.delete(
            "/colleges/{college}/question-banks/{bank}",
            question_banks::destroy,
        );
        route.get("/colleges/{college}/question-topics", question_banks::topics);
        route.post("/colleges/{college}/question-topics", question_banks::store_topic);
        route.patch(
            "/colleges/{college}/question-topics/{topic}",
            question_banks::update_topic,
        );
        route.delete(
            "/colleges/{college}/question-topics/{topic}",
            question_banks::destroy_topic,
        );

        route.get("/colleges/{college}/questions", questions::index);
        route.post("/colleges/{college}/questions", questions::store);
        route.get("/colleges/{college}/questions/export", questions::export);
        route.get(
            "/colleges/{college}/questions/import-template",
            questions::import_template,
        );
        route.post("/colleges/{college}/questions/import", questions::import);
        route.get("/colleges/{college}/questions/{question}", questions::show);
        route.patch("/colleges/{college}/questions/{question}", questions::update);
        route.post("/colleges/{college}/questions/{question}/review", questions::review);
        route.get(
            "/colleges/{college}/questions/{question}/versions",
            questions::versions,
        );

        route.get("/colleges/{college}/examinations", examinations::index);
        route.post("/colleges/{college}/examinations", examinations::store);
        route.get(
            "/colleges/{college}/examinations/{examination}",
            examinations::show,
        );
        route.patch(
            "/colleges/{college}/examinations/{examination}",
            examinations::update,
        );
        route.delete(
            "/colleges/{college}/examinations/{examination}",
            examinations::destroy,
        );
        route.post(
            "/colleges/{college}/examinations/{examination}/items",
            examinations::add_items,
        );
        route.delete(
            "/colleges/{college}/examinations/{examination}/items/{item}",
            examinations::remove_item,
        );
        route.post(
            "/colleges/{college}/examinations/{examination}/pools",
            examinations::add_pool,
        );
        route.delete(
            "/colleges/{college}/examinations/{examination}/pools/{pool}",
            examinations::remove_pool,
        );
        route.get(
            "/colleges/{college}/examinations/{examination}/preview",
            examinations::preview,
        );
        route.post(
            "/colleges/{college}/examinations/{examination}/submit",
            examinations::submit,
        );
        route.post(
            "/colleges/{college}/examinations/{examination}/start-review",
            examinations::start_review,
        );
        route.post(
            "/colleges/{college}/examinations/{examination}/return",
            examinations::return_exam,
        );
        route.post(
            "/colleges/{college}/examinations/{examination}/approve",
            examinations::approve,
        );
        route.post(
            "/colleges/{college}/examinations/{examination}/publish",
            examinations::publish,
        );
        route.post(
            "/colleges/{college}/examinations/{examination}/unpublish",
            examinations::unpublish,
        );
        route.get("/colleges/{college}/examination-queue", examinations::queue);
        route.get(
            "/colleges/{college}/examination-workflow",
            examinations::workflow_show,
        );
        route.patch(
            "/colleges/{college}/examination-workflow",
            examinations::workflow_update,
        );
        route.get(
            "/colleges/{college}/examinations/{examination}/workflow-events",
            examinations::workflow_events,
        );
        route.post(
            "/colleges/{college}/examinations/{examination}/assign-centres",
            examinations::assign_centres,
        );
        route.get(
            "/colleges/{college}/examination-packages",
            examinations::packages_index,
        );
        route.get(
            "/colleges/{college}/examination-packages/{package}",
            examinations::packages_show,
        );
        route.post(
            "/colleges/{college}/examination-packages/{package}/distribute",
            examinations::packages_distribute,
        );

        // Phase 18 — scoring / results
        route.get("/colleges/{college}/results", results::index);
        route.get("/colleges/{college}/results/{result}", results::show);
        route.post(
            "/colleges/{college}/results/{result}/approve",
            results::approve,
        );
        route.post(
            "/colleges/{college}/results/{result}/publish",
            results::publish,
        );
        route.post(
            "/colleges/{college}/examinations/{examination}/score-inbound",
            results::score_inbound,
        );

        // Phase 19 — reports / analytics
        route.get("/colleges/{college}/reports/summary", reports::summary);
        route.get("/colleges/{college}/reports/attendance", reports::attendance);
        route.get("/colleges/{college}/results/export", reports::export_results);

        // Live Monitoring (Phase 17 follow-on) — Master aggregates from sync
        route.get("/colleges/{college}/monitoring/overview", monitoring::overview);
        route.get("/colleges/{college}/monitoring/centres", monitoring::centres);
        route.get("/colleges/{college}/monitoring/activity", monitoring::activity);

        route.get("/centres", centres::index);
        route.post("/centres", centres::store);
        route.get("/centre-servers", centres::servers_index);
        route.get("/centres/{centre}", centres::show);
        route.post("/centres/{centre}/approve", centres::approve);
        route.post("/centres/{centre}/activate", centres::activate);
        route.post("/centres/{centre}/suspend", centres::suspend);
        route.post(
            "/centres/{centre}/authorize-college",
            centres::authorize_college,
        );
        route.post("/centres/{centre}/servers", centres::register_server);
        route.post(
            "/centres/{centre}/servers/{server}/activate",
            centres::activate_server,
        );
        route.post(
            "/centres/{centre}/servers/{server}/revoke",
            centres::revoke_server,
        );
        route.post(
            "/centres/{centre}/servers/{server}/heartbeat",
            centres::heartbeat,
        );
        route.get("/colleges/{college}/centres", centres::for_college);
    });

    route.fallback(async || laravel::abort(404));
}

//! Phase 12 — Centre Runtime M2M sync endpoints (no Sanctum user).

use laravel::db::Json as DbJson;
use laravel::http::Request;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Dates;
use laravel::validation::ValidRequest;
use serde_json::{json, Value};

use crate::models::{
    AcademicLevel, Candidate, CentreCollegeAuthorization, CentrePackageAcknowledgement,
    CentreSyncInboundEvent, College, Examination, ExaminationCentre, ExaminationPackage,
    Programme, Registration,
};
use crate::support::api_error::json_error;
use crate::support::centre_sync_auth::{authenticate, package_assigned_to_centre};
use crate::support::package_signer;

/// Centres may pull packages during the exam window: from the start calendar
/// day through `ends_at` (or indefinitely after start day when `ends_at` is unset).
/// Before the start day, and after `ends_at`, downloads stop.
fn exam_downloadable_for_centre(exam: &Examination) -> bool {
    let Some(starts_at) = exam.starts_at else {
        return false;
    };
    // Not yet the exam's start calendar day.
    if starts_at.is_future() && !starts_at.is_today() {
        return false;
    }
    if let Some(ends_at) = exam.ends_at {
        if ends_at.is_past() {
            return false;
        }
    }
    true
}

async fn load_exam_for_package(pkg: &ExaminationPackage) -> laravel::Result<Option<Examination>> {
    Ok(Examination::query()
        .filter(Examination::id.eq(pkg.examination_id))
        .filter(Examination::college_id.eq(pkg.college_id))
        .first()
        .await?)
}

/// Prefer owner college; otherwise first authorized college for this centre.
async fn resolve_college_for_centre(
    centre: &ExaminationCentre,
) -> laravel::Result<Option<College>> {
    if let Some(owner_id) = centre.owner_college_id {
        if let Some(college) = College::find(owner_id).await? {
            return Ok(Some(college));
        }
    }
    let Some(auth) = CentreCollegeAuthorization::query()
        .filter(CentreCollegeAuthorization::centre_id.eq(centre.id))
        .filter(CentreCollegeAuthorization::status.eq("authorized".to_string()))
        .order_by(CentreCollegeAuthorization::authorized_at.asc())
        .first()
        .await?
    else {
        return Ok(None);
    };
    Ok(College::find(auth.college_id).await?)
}

/// Identity of the Master centre / server that these Basic credentials authenticate as.
pub async fn me(request: Request) -> laravel::Result<Response> {
    let auth = match authenticate(&request).await? {
        Ok(a) => a,
        Err(response) => return Ok(response),
    };
    let Some(centre) = ExaminationCentre::find(auth.server.centre_id).await? else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "centre_not_found",
            "Centre linked to these credentials was not found.",
        ));
    };
    let college = resolve_college_for_centre(&centre).await?;
    Ok(Json(json!({
        "centre": {
            "id": centre.id,
            "code": centre.code,
            "name": centre.name,
            "status": centre.status,
            "type": centre.centre_type,
            "address": centre.address,
            "city": centre.city,
            "country": centre.country,
            "capacity": centre.capacity,
            "college_id": college.as_ref().map(|c| c.id),
            "college_code": college.as_ref().map(|c| c.code.clone()),
            "college_name": college.as_ref().map(|c| c.name.clone()),
        },
        "server": {
            "id": auth.server.id,
            "server_code": auth.server.server_code,
            "client_id": auth.server.client_id,
            "status": auth.server.status,
        },
        "master_base": Value::Null,
    }))
    .into_response())
}

pub async fn signing_key(request: Request) -> laravel::Result<Response> {
    if let Err(response) = authenticate(&request).await? {
        return Ok(response);
    }
    Ok(Json(package_signer::public_key_info()).into_response())
}

#[laravel::query]
pub struct ManifestQuery {
    pub since: Option<String>,
}

pub async fn manifest(
    Query(query): Query<ManifestQuery>,
    request: Request,
) -> laravel::Result<Response> {
    let auth = match authenticate(&request).await? {
        Ok(a) => a,
        Err(response) => return Ok(response),
    };
    let centre_id = auth.server.centre_id;

    let packages = ExaminationPackage::query()
        .filter(ExaminationPackage::status.eq("ready".to_string()))
        .order_by(ExaminationPackage::created_at.asc())
        .get()
        .await?;

    let mut envelopes = Vec::new();
    for pkg in packages {
        if !package_assigned_to_centre(&pkg.assigned_centres, centre_id) {
            continue;
        }
        let Some(exam) = load_exam_for_package(&pkg).await? else {
            continue;
        };
        if !exam_downloadable_for_centre(&exam) {
            continue;
        }
        let updated = pkg.updated_at.to_string();
        if let Some(since) = &query.since {
            if updated.as_str() <= since.as_str() {
                continue;
            }
        }
        envelopes.push(json!({
            "schema_version": 1,
            "event_id": pkg.id,
            "entity_type": "examination_package",
            "entity_id": pkg.id.to_string(),
            "direction": "master_to_centre",
            "content_sha256": pkg.content_sha256,
            "updated_at": updated,
            "payload": {
                "package_id": pkg.id,
                "version": pkg.version,
                "title": pkg.title,
                "examination_id": pkg.examination_id,
                "college_id": pkg.college_id,
                "starts_at": exam.starts_at,
                "ends_at": exam.ends_at,
            }
        }));
    }

    let auths = CentreCollegeAuthorization::query()
        .filter(CentreCollegeAuthorization::centre_id.eq(centre_id))
        .filter(CentreCollegeAuthorization::status.eq("authorized".to_string()))
        .get()
        .await?;
    if !auths.is_empty() {
        let updated = auths
            .iter()
            .map(|a| a.updated_at.to_string())
            .max()
            .unwrap_or_else(|| laravel::now().to_string());
        let include = query
            .since
            .as_ref()
            .map(|s| updated.as_str() > s.as_str())
            .unwrap_or(true);
        if include {
            envelopes.push(json!({
                "schema_version": 1,
                "event_id": laravel::str::uuid7(),
                "entity_type": "centre_authorization",
                "entity_id": centre_id.to_string(),
                "direction": "master_to_centre",
                "content_sha256": null,
                "updated_at": updated,
                "payload": {
                    "centre_id": centre_id,
                    "colleges": auths.iter().map(|a| json!({
                        "college_id": a.college_id,
                        "status": a.status,
                    })).collect::<Vec<_>>()
                }
            }));
        }
    }

    let next_cursor = envelopes
        .iter()
        .filter_map(|e| e.get("updated_at").and_then(|v| v.as_str()).map(|s| s.to_string()))
        .max();

    Ok(Json(json!({
        "schema_version": 1,
        "next_cursor": next_cursor,
        "envelopes": envelopes,
    }))
    .into_response())
}

pub async fn package_show(
    Params(package_id): Params<Uuid>,
    request: Request,
) -> laravel::Result<Response> {
    let auth = match authenticate(&request).await? {
        Ok(a) => a,
        Err(response) => return Ok(response),
    };
    let Some(pkg) = ExaminationPackage::query()
        .filter(ExaminationPackage::id.eq(package_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Package not found.",
        ));
    };
    if !package_assigned_to_centre(&pkg.assigned_centres, auth.server.centre_id) {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "not_assigned",
            "Package is not assigned to this centre.",
        ));
    }
    let Some(exam) = load_exam_for_package(&pkg).await? else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Examination for this package was not found.",
        ));
    };
    if !exam_downloadable_for_centre(&exam) {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "not_in_exam_window",
            "This examination is not available for download right now. Centres can only download papers during the scheduled exam window.",
        ));
    }

    let body = json!({
        "manifest": (*pkg.manifest).clone(),
        "signature": (*pkg.signature).clone(),
        "payload": (*pkg.payload).clone(),
    });
    Ok(Json(body).into_response())
}

/// Registered / eligible candidates for a package (not part of the signed paper payload).
pub async fn package_roster(
    Params(package_id): Params<Uuid>,
    request: Request,
) -> laravel::Result<Response> {
    let auth = match authenticate(&request).await? {
        Ok(a) => a,
        Err(response) => return Ok(response),
    };
    let Some(pkg) = ExaminationPackage::query()
        .filter(ExaminationPackage::id.eq(package_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Package not found.",
        ));
    };
    if !package_assigned_to_centre(&pkg.assigned_centres, auth.server.centre_id) {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "not_assigned",
            "Package is not assigned to this centre.",
        ));
    }
    let Some(exam) = load_exam_for_package(&pkg).await? else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Examination for this package was not found.",
        ));
    };
    if !exam_downloadable_for_centre(&exam) {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "not_in_exam_window",
            "This examination is not available for download right now. Centres can only download papers during the scheduled exam window.",
        ));
    }

    let mut rows = Registration::query()
        .filter(Registration::examination_id.eq(Some(pkg.examination_id)))
        .filter(Registration::status.eq("registered".to_string()))
        .with(Registration::candidate)
        .get()
        .await?;

    // Fallback: course-scoped registrations when none are linked to the examination id.
    if rows.is_empty() {
        if let (Some(course_id), Some(session_id)) = (exam.course_id, exam.session_id) {
            let mut q = Registration::query()
                .filter(Registration::college_id.eq(exam.college_id))
                .filter(Registration::mode.eq("course".to_string()))
                .filter(Registration::status.eq("registered".to_string()))
                .filter(Registration::course_id.eq(Some(course_id)))
                .filter(Registration::session_id.eq(Some(session_id)))
                .with(Registration::candidate);
            if let Some(semester_id) = exam.semester_id {
                q = q.filter(Registration::semester_id.eq(Some(semester_id)));
            }
            rows = q.get().await?;
        }
    }

    let programmes = Programme::query()
        .filter(Programme::college_id.eq(exam.college_id))
        .get()
        .await?;
    let levels = AcademicLevel::query()
        .filter(AcademicLevel::college_id.eq(exam.college_id))
        .get()
        .await?;
    // Centres show compact codes on exam-day tables (not full programme/level names).
    let programme_code = |id: Option<Uuid>| -> Option<String> {
        id.and_then(|pid| {
            programmes.iter().find(|p| p.id == pid).map(|p| {
                if p.code.is_empty() {
                    p.name.clone()
                } else {
                    p.code.clone()
                }
            })
        })
    };
    let level_code = |id: Option<Uuid>| -> Option<String> {
        id.and_then(|lid| {
            levels.iter().find(|l| l.id == lid).map(|l| {
                if l.code.is_empty() {
                    l.name.clone()
                } else {
                    l.code.clone()
                }
            })
        })
    };

    let mut candidates = Vec::new();
    for registration in rows {
        let candidate: &Candidate = &registration.candidate;
        if candidate.status != "active" {
            continue;
        }
        let full_name = [
            candidate.first_name.as_str(),
            candidate.other_names.as_deref().unwrap_or(""),
            candidate.last_name.as_str(),
        ]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
        let programme = programme_code(candidate.programme_id);
        let level = level_code(candidate.level_id);
        candidates.push(json!({
            "candidate_id": candidate.id,
            "candidate_number": candidate.candidate_number,
            "first_name": candidate.first_name,
            "last_name": candidate.last_name,
            "other_names": candidate.other_names,
            "full_name": full_name,
            "programme_id": candidate.programme_id,
            "programme": programme.clone(),
            "programme_code": programme.clone(),
            "programme_name": programme,
            "level_id": candidate.level_id,
            "level": level.clone(),
            "level_code": level.clone(),
            "level_name": level,
            "registration_id": registration.id,
            "registration_status": registration.status,
            "registration_mode": registration.mode,
        }));
    }
    candidates.sort_by(|a, b| {
        let an = a.get("candidate_number").and_then(|v| v.as_str()).unwrap_or("");
        let bn = b.get("candidate_number").and_then(|v| v.as_str()).unwrap_or("");
        an.cmp(bn)
    });

    Ok(Json(json!({
        "package_id": pkg.id,
        "examination_id": pkg.examination_id,
        "title": pkg.title,
        "count": candidates.len(),
        "candidates": candidates,
    }))
    .into_response())
}

#[laravel::input]
#[validate(anyone)]
pub struct AckPackage {
    pub verified: Option<bool>,
    pub content_sha256: Option<String>,
}

pub async fn package_ack(
    Params(package_id): Params<Uuid>,
    form: ValidRequest<AckPackage>,
) -> laravel::Result<Response> {
    let auth = match authenticate(form.request()).await? {
        Ok(a) => a,
        Err(response) => return Ok(response),
    };
    let Some(mut pkg) = ExaminationPackage::query()
        .filter(ExaminationPackage::id.eq(package_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Package not found.",
        ));
    };
    if !package_assigned_to_centre(&pkg.assigned_centres, auth.server.centre_id) {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "not_assigned",
            "Package is not assigned to this centre.",
        ));
    }

    let existing = CentrePackageAcknowledgement::query()
        .filter(CentrePackageAcknowledgement::package_id.eq(package_id))
        .filter(CentrePackageAcknowledgement::centre_id.eq(auth.server.centre_id))
        .first()
        .await?;

    let pull_count = if let Some(mut ack) = existing {
        let next = ack.pull_count.max(1).saturating_add(1);
        update!(ack {
            pull_count: next,
            server_id: Some(auth.server.id),
            content_sha256: form.content_sha256.clone(),
            verified: form.verified.unwrap_or(true),
        })
        .await?;
        next
    } else {
        create!(CentrePackageAcknowledgement {
            id: laravel::str::uuid7(),
            package_id,
            centre_id: auth.server.centre_id,
            server_id: Some(auth.server.id),
            content_sha256: form.content_sha256.clone(),
            verified: form.verified.unwrap_or(true),
            pull_count: 1i32,
        })
        .await?;
        1i32
    };

    if pkg.distributed_at.is_none() {
        update!(pkg {
            distributed_at: Some(laravel::now()),
        })
        .await?;
    }

    Ok(Json(json!({
        "ok": true,
        "package_id": package_id,
        "pull_count": pull_count,
    }))
    .into_response())
}

#[laravel::input]
#[validate(anyone)]
pub struct SyncEventsBody {
    pub events: Vec<Value>,
}

pub async fn events(form: ValidRequest<SyncEventsBody>) -> laravel::Result<Response> {
    let auth = match authenticate(form.request()).await? {
        Ok(a) => a,
        Err(response) => return Ok(response),
    };

    let mut acked = Vec::new();
    let mut duplicates = Vec::new();
    let mut rejected = Vec::new();

    for event in &form.events {
        let Some(event_id) = event
            .get("event_id")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<Uuid>().ok())
        else {
            rejected.push(json!({ "error": "missing event_id", "event": event }));
            continue;
        };
        let entity_type = event
            .get("entity_type")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();
        let payload = event.get("payload").cloned().unwrap_or(json!({}));

        let existing: Option<CentreSyncInboundEvent> = CentreSyncInboundEvent::query()
            .filter(CentreSyncInboundEvent::event_id.eq(event_id))
            .first()
            .await?;
        if existing.is_some() {
            duplicates.push(event_id);
            continue;
        }

        let stored_entity = entity_type.clone();
        create!(CentreSyncInboundEvent {
            event_id,
            centre_id: auth.server.centre_id,
            server_id: Some(auth.server.id),
            entity_type,
            payload: DbJson(payload.clone()),
        })
        .await?;
        // Phase 18 — score submissions into provisional examination_results.
        let _ = crate::support::results_service::maybe_score_inbound_event(
            &stored_entity,
            &payload,
            auth.server.centre_id,
            event_id,
        )
        .await?;
        acked.push(event_id);
    }

    Ok(Json(json!({
        "acked": acked,
        "duplicates": duplicates,
        "rejected": rejected,
    }))
    .into_response())
}

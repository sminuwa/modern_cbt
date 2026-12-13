//! Phase 17 follow-on — Master Live Monitoring aggregates (no Runtime WebSocket).

use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

use crate::models::{
    CentreCollegeAuthorization, CentrePackageAcknowledgement, CentreServer, CentreSyncInboundEvent,
    Examination, ExaminationCentre, ExaminationPackage, ExaminationResult,
};

pub const ONLINE_MAX_AGE_SECS: i64 = 300;

fn now_ts() -> Timestamp {
    laravel::now().timestamp()
}

fn age_secs(ts: &Timestamp) -> i64 {
    now_ts().as_second() - ts.as_second()
}

pub fn is_online(last_seen: Option<&Timestamp>) -> bool {
    last_seen
        .map(|ts| age_secs(ts) <= ONLINE_MAX_AGE_SECS)
        .unwrap_or(false)
}

pub async fn college_centre_ids(college_id: Uuid) -> laravel::Result<Vec<Uuid>> {
    let owned = ExaminationCentre::query()
        .filter(ExaminationCentre::owner_college_id.eq(college_id))
        .get()
        .await?;
    let auths = CentreCollegeAuthorization::query()
        .filter(CentreCollegeAuthorization::college_id.eq(college_id))
        .filter(CentreCollegeAuthorization::status.eq("authorized".to_string()))
        .get()
        .await?;
    let mut set: HashSet<Uuid> = owned.iter().map(|c| c.id).collect();
    for a in &auths {
        set.insert(a.centre_id);
    }
    Ok(set.into_iter().collect())
}

fn payload_str(payload: &Value, keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Some(v) = payload.get(*key).and_then(|x| x.as_str()) {
            let t = v.trim();
            if !t.is_empty() {
                return Some(t.to_string());
            }
        }
    }
    None
}

fn event_exam_id(
    payload: &Value,
    package_to_exam: &HashMap<Uuid, Uuid>,
    exam_filter: Option<Uuid>,
) -> Option<Uuid> {
    let from_exam = payload_str(payload, &["examination_id", "exam_id"])
        .and_then(|s| s.parse::<Uuid>().ok());
    let from_pkg = payload_str(payload, &["package_id"])
        .and_then(|s| s.parse::<Uuid>().ok())
        .and_then(|pid| package_to_exam.get(&pid).copied());
    let id = from_exam.or(from_pkg)?;
    if let Some(want) = exam_filter {
        if id != want {
            return None;
        }
    }
    Some(id)
}

fn is_ops_entity(entity: &str) -> bool {
    let e = entity.to_ascii_lowercase();
    matches!(
        e.as_str(),
        "attendance"
            | "submission"
            | "submissions"
            | "answers"
            | "result"
            | "results"
            | "attempt"
            | "attempts"
    ) || e.contains("attendance")
        || e.contains("submission")
        || e.contains("result")
        || e.contains("attempt")
}

pub async fn overview(college_id: Uuid, examination_id: Option<Uuid>) -> laravel::Result<Value> {
    let centre_ids = college_centre_ids(college_id).await?;
    let centres = if centre_ids.is_empty() {
        Vec::new()
    } else {
        ExaminationCentre::query()
            .filter(ExaminationCentre::id.is_in(centre_ids.clone()))
            .get()
            .await?
    };

    let mut online = 0u64;
    let mut stale = 0u64;
    let mut last_seen_max: Option<Timestamp> = None;
    for c in &centres {
        if is_online(c.last_seen_at.as_ref()) {
            online += 1;
        } else if c.last_seen_at.is_some() {
            stale += 1;
        } else {
            stale += 1;
        }
        if let Some(ts) = c.last_seen_at {
            if last_seen_max.map(|m| ts.as_second() > m.as_second()).unwrap_or(true) {
                last_seen_max = Some(ts);
            }
        }
    }

    let packages = if let Some(exam_id) = examination_id {
        ExaminationPackage::query()
            .filter(ExaminationPackage::college_id.eq(college_id))
            .filter(ExaminationPackage::examination_id.eq(exam_id))
            .get()
            .await?
    } else {
        ExaminationPackage::query()
            .filter(ExaminationPackage::college_id.eq(college_id))
            .get()
            .await?
    };
    let package_ids: Vec<Uuid> = packages.iter().map(|p| p.id).collect();
    let mut package_to_exam: HashMap<Uuid, Uuid> = HashMap::new();
    for p in &packages {
        package_to_exam.insert(p.id, p.examination_id);
    }

    let mut pull_acks = 0u64;
    let mut pull_times = 0u64;
    if !package_ids.is_empty() {
        let acks = CentrePackageAcknowledgement::query()
            .filter(CentrePackageAcknowledgement::package_id.is_in(package_ids))
            .get()
            .await?;
        pull_acks = acks.len() as u64;
        for a in &acks {
            pull_times += if a.pull_count > 0 {
                a.pull_count as u64
            } else {
                1
            };
        }
    }

    let inbound = if centre_ids.is_empty() {
        Vec::new()
    } else {
        CentreSyncInboundEvent::query()
            .filter(CentreSyncInboundEvent::centre_id.is_in(centre_ids.clone()))
            .order_by(CentreSyncInboundEvent::created_at.desc())
            .get()
            .await?
    };

    let cutoff_1h = now_ts().as_second() - 3600;
    let mut attendance_1h = 0u64;
    let mut submission_events_1h = 0u64;
    let mut inbound_1h = 0u64;
    for ev in &inbound {
        if !is_ops_entity(&ev.entity_type) {
            continue;
        }
        if examination_id.is_some()
            && event_exam_id(&ev.payload, &package_to_exam, examination_id).is_none()
        {
            continue;
        }
        if ev.created_at.as_second() < cutoff_1h {
            continue;
        }
        inbound_1h += 1;
        let et = ev.entity_type.to_ascii_lowercase();
        if et.contains("attendance") {
            attendance_1h += 1;
        }
        if et.contains("submission") || et == "answers" {
            submission_events_1h += 1;
        }
    }

    let mut results_query = ExaminationResult::query()
        .filter(ExaminationResult::college_id.eq(college_id));
    if let Some(exam_id) = examination_id {
        results_query = results_query.filter(ExaminationResult::examination_id.eq(exam_id));
    }
    let results = results_query.get().await?;
    let day_prefix = now_ts().to_string();
    let day = day_prefix.get(0..10).unwrap_or("");
    let mut scored_today = 0u64;
    let mut provisional = 0u64;
    for r in &results {
        if r.status == "provisional" {
            provisional += 1;
        }
        if r.scored_at.to_string().starts_with(day) {
            scored_today += 1;
        }
    }

    let exam_title = if let Some(exam_id) = examination_id {
        Examination::query()
            .filter(Examination::id.eq(exam_id))
            .filter(Examination::college_id.eq(college_id))
            .first()
            .await?
            .map(|e| e.title)
    } else {
        None
    };

    Ok(json!({
        "examination_id": examination_id,
        "examination_title": exam_title,
        "centres_total": centres.len(),
        "centres_online": online,
        "centres_stale": stale,
        "last_centre_seen_at": last_seen_max,
        "package_acknowledgements": pull_acks,
        "package_pulls": pull_times,
        "inbound_events_1h": inbound_1h,
        "attendance_events_1h": attendance_1h,
        "submission_events_1h": submission_events_1h,
        "results_scored_today": scored_today,
        "results_provisional": provisional,
        "results_total": results.len(),
        "online_window_seconds": ONLINE_MAX_AGE_SECS,
        "note": "Aggregated from Master centre sync heartbeats and inbound events. Hall workstation/incident live state remains on Centre Manager.",
        "generated_at": now_ts(),
    }))
}

pub async fn centres(college_id: Uuid, examination_id: Option<Uuid>) -> laravel::Result<Value> {
    let centre_ids = college_centre_ids(college_id).await?;
    if centre_ids.is_empty() {
        return Ok(json!({ "data": [] }));
    }

    let centres = ExaminationCentre::query()
        .filter(ExaminationCentre::id.is_in(centre_ids.clone()))
        .order_by(ExaminationCentre::name.asc())
        .get()
        .await?;

    let servers = CentreServer::query()
        .filter(CentreServer::centre_id.is_in(centre_ids.clone()))
        .get()
        .await?;
    let mut heartbeat_by_centre: HashMap<Uuid, Timestamp> = HashMap::new();
    for s in &servers {
        if let Some(hb) = s.last_heartbeat_at {
            let entry = heartbeat_by_centre.entry(s.centre_id).or_insert(hb);
            if hb.as_second() > entry.as_second() {
                *entry = hb;
            }
        }
    }

    let packages = if let Some(exam_id) = examination_id {
        ExaminationPackage::query()
            .filter(ExaminationPackage::college_id.eq(college_id))
            .filter(ExaminationPackage::examination_id.eq(exam_id))
            .get()
            .await?
    } else {
        Vec::new()
    };
    let package_ids: Vec<Uuid> = packages.iter().map(|p| p.id).collect();
    let mut package_to_exam: HashMap<Uuid, Uuid> = HashMap::new();
    for p in &packages {
        package_to_exam.insert(p.id, p.examination_id);
    }

    let mut pulls_by_centre: HashMap<Uuid, u64> = HashMap::new();
    if !package_ids.is_empty() {
        for ack in CentrePackageAcknowledgement::query()
            .filter(CentrePackageAcknowledgement::package_id.is_in(package_ids))
            .get()
            .await?
        {
            *pulls_by_centre.entry(ack.centre_id).or_default() += if ack.pull_count > 0 {
                ack.pull_count as u64
            } else {
                1
            };
        }
    }

    let inbound = CentreSyncInboundEvent::query()
        .filter(CentreSyncInboundEvent::centre_id.is_in(centre_ids.clone()))
        .get()
        .await?;

    let mut attendance_by_centre: HashMap<Uuid, u64> = HashMap::new();
    let mut submission_by_centre: HashMap<Uuid, u64> = HashMap::new();
    let mut last_inbound_by_centre: HashMap<Uuid, Timestamp> = HashMap::new();
    for ev in &inbound {
        if !is_ops_entity(&ev.entity_type) {
            continue;
        }
        if examination_id.is_some()
            && event_exam_id(&ev.payload, &package_to_exam, examination_id).is_none()
            && !package_to_exam.is_empty()
        {
            // When filtering by exam but event has no exam/package ref, skip.
            continue;
        }
        if examination_id.is_some() && package_to_exam.is_empty() {
            continue;
        }
        let et = ev.entity_type.to_ascii_lowercase();
        if et.contains("attendance") {
            *attendance_by_centre.entry(ev.centre_id).or_default() += 1;
        }
        if et.contains("submission") || et == "answers" {
            *submission_by_centre.entry(ev.centre_id).or_default() += 1;
        }
        let entry = last_inbound_by_centre
            .entry(ev.centre_id)
            .or_insert(ev.created_at);
        if ev.created_at.as_second() > entry.as_second() {
            *entry = ev.created_at;
        }
    }

    let mut results_query = ExaminationResult::query()
        .filter(ExaminationResult::college_id.eq(college_id));
    if let Some(exam_id) = examination_id {
        results_query = results_query.filter(ExaminationResult::examination_id.eq(exam_id));
    }
    let mut scored_by_centre: HashMap<Uuid, u64> = HashMap::new();
    for r in results_query.get().await? {
        if let Some(cid) = r.centre_id {
            *scored_by_centre.entry(cid).or_default() += 1;
        }
    }

    let rows: Vec<Value> = centres
        .iter()
        .map(|c| {
            let online = is_online(c.last_seen_at.as_ref());
            json!({
                "id": c.id,
                "code": c.code,
                "name": c.name,
                "status": c.status,
                "sync_status": c.sync_status,
                "online": online,
                "connectivity": if online { "online" } else if c.last_seen_at.is_some() { "stale" } else { "unknown" },
                "last_seen_at": c.last_seen_at,
                "last_heartbeat_at": heartbeat_by_centre.get(&c.id),
                "package_pulls": pulls_by_centre.get(&c.id).copied().unwrap_or(0),
                "attendance_events": attendance_by_centre.get(&c.id).copied().unwrap_or(0),
                "submission_events": submission_by_centre.get(&c.id).copied().unwrap_or(0),
                "results_scored": scored_by_centre.get(&c.id).copied().unwrap_or(0),
                "last_inbound_at": last_inbound_by_centre.get(&c.id),
            })
        })
        .collect();

    Ok(json!({ "data": rows }))
}

pub async fn activity(
    college_id: Uuid,
    examination_id: Option<Uuid>,
    entity_type: Option<&str>,
    centre_id: Option<Uuid>,
    limit: usize,
) -> laravel::Result<Value> {
    let mut centre_ids = college_centre_ids(college_id).await?;
    if let Some(cid) = centre_id {
        if !centre_ids.contains(&cid) {
            return Ok(json!({ "data": [] }));
        }
        centre_ids = vec![cid];
    }
    if centre_ids.is_empty() {
        return Ok(json!({ "data": [] }));
    }

    let packages = ExaminationPackage::query()
        .filter(ExaminationPackage::college_id.eq(college_id))
        .get()
        .await?;
    let mut package_to_exam: HashMap<Uuid, Uuid> = HashMap::new();
    for p in &packages {
        package_to_exam.insert(p.id, p.examination_id);
    }

    let centres = ExaminationCentre::query()
        .filter(ExaminationCentre::id.is_in(centre_ids.clone()))
        .get()
        .await?;
    let centre_names: HashMap<Uuid, String> = centres
        .iter()
        .map(|c| (c.id, format!("{} — {}", c.code, c.name)))
        .collect();

    let inbound = CentreSyncInboundEvent::query()
        .filter(CentreSyncInboundEvent::centre_id.is_in(centre_ids))
        .order_by(CentreSyncInboundEvent::created_at.desc())
        .get()
        .await?;

    let entity_filter = entity_type
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_lowercase());

    let mut rows = Vec::new();
    for ev in &inbound {
        if !is_ops_entity(&ev.entity_type) {
            continue;
        }
        if let Some(ref want) = entity_filter {
            if !ev.entity_type.to_ascii_lowercase().contains(want) {
                continue;
            }
        }
        if examination_id.is_some()
            && event_exam_id(&ev.payload, &package_to_exam, examination_id).is_none()
        {
            continue;
        }
        let candidate = payload_str(
            &ev.payload,
            &["candidate_number", "candidate_no", "reg_number"],
        );
        rows.push(json!({
            "event_id": ev.event_id,
            "centre_id": ev.centre_id,
            "centre_label": centre_names.get(&ev.centre_id),
            "entity_type": ev.entity_type,
            "candidate_number": candidate,
            "examination_id": event_exam_id(&ev.payload, &package_to_exam, None),
            "created_at": ev.created_at,
        }));
        if rows.len() >= limit {
            break;
        }
    }

    Ok(json!({ "data": rows }))
}

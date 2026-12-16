use anyhow::{bail, Context, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::SqlitePool;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalExam {
    pub package_id: String,
    pub title: String,
    pub version: String,
    pub schedule: Value,
    pub readiness: String,
    pub status: String,
    pub content_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workstation {
    pub id: Uuid,
    pub device_id: String,
    pub display_name: String,
    pub ip: Option<String>,
    pub client_version: Option<String>,
    pub status: String,
    pub last_seen_at: Option<String>,
    pub assigned_exam_id: Option<String>,
    /// Signed-in candidate (set automatically on login / start).
    pub current_candidate_number: Option<String>,
    pub current_candidate_name: Option<String>,
    /// Examination the signed-in candidate is on (set on start, or sole eligible exam at login).
    pub current_package_id: Option<String>,
    pub health: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttendanceRecord {
    pub id: Uuid,
    pub exam_id: String,
    pub candidate_number: String,
    pub candidate_name: String,
    pub checked_in_at: String,
    pub method: String,
    pub camera_status: String,
    pub fingerprint_status: String,
    pub evidence_uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExamCandidate {
    pub package_id: String,
    pub candidate_number: String,
    pub candidate_name: String,
    pub candidate_id: Option<String>,
    pub programme: Option<String>,
    pub level: Option<String>,
    pub registration_status: String,
    pub checked_in: bool,
    /// None when the candidate has not started an attempt on this centre.
    pub attempt_status: Option<String>,
    pub locked: bool,
    pub extra_minutes: i32,
    pub started_at: Option<String>,
    pub ended_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidateSession {
    pub id: Uuid,
    pub package_id: String,
    pub candidate_number: String,
    pub status: String,
    pub locked: bool,
    pub extra_minutes: i32,
    pub started_at: Option<String>,
    pub ended_at: Option<String>,
    pub last_action: Option<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CandidateSessionAction {
    /// Invigilator forced stop — status `ended`.
    End,
    /// Candidate client submit — status `submitted`.
    Submit,
    Restart,
    AdjustTime,
    Unlock,
}

impl CandidateSessionAction {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "end" | "end_exam" => Some(Self::End),
            "submit" | "submit_exam" | "candidate_submit" => Some(Self::Submit),
            "restart" | "restart_exam" => Some(Self::Restart),
            "adjust_time" | "adjust-time" | "extra_time" => Some(Self::AdjustTime),
            "unlock" | "unlock_seat" | "release_seat" => Some(Self::Unlock),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::End => "end",
            Self::Submit => "submit",
            Self::Restart => "restart",
            Self::AdjustTime => "adjust_time",
            Self::Unlock => "unlock",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareDevice {
    pub id: Uuid,
    pub workstation_id: Option<Uuid>,
    pub kind: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub driver_version: Option<String>,
    pub status: String,
    pub last_checked_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncidentRecord {
    pub id: Uuid,
    pub package_id: String,
    pub candidate_number: Option<String>,
    pub workstation_id: Option<Uuid>,
    pub category: String,
    pub description: Option<String>,
    pub evidence_uri: Option<String>,
    pub recorded_by: Option<String>,
    pub status: String,
    pub resolution_notes: Option<String>,
    pub resolved_by: Option<String>,
    pub resolved_at: Option<String>,
    pub created_at: String,
}

pub const INCIDENT_CATEGORIES: &[&str] = &[
    "workstation_disconnected",
    "client_closed",
    "camera_unavailable",
    "exam_interrupted",
    "assistance_requested",
    "unauthorized_activity",
    "other",
];

pub fn incident_category_ok(category: &str) -> bool {
    INCIDENT_CATEGORIES.contains(&category)
}

/// Upsert local exams from verified sync packages (after pull or on demand).
pub async fn sync_exams_from_packages(pool: &SqlitePool) -> Result<u64> {
    let rows = sqlx::query_as::<_, (String, String, String)>(
        "SELECT package_id, version, content_sha256 FROM sync_packages WHERE status = 'verified'",
    )
    .fetch_all(pool)
    .await
    .context("list sync packages")?;
    let mut n = 0u64;
    for (package_id, version, sha) in rows {
        let bundle = load_package_json(&package_id, pool).await;
        let loaded_title = bundle.as_ref().and_then(title_from_package_value);
        let schedule = bundle
            .as_ref()
            .map(schedule_from_package)
            .unwrap_or_else(|| json!({ "attempt_limit": 1 }));
        let fallback = format!("Examination {}", &package_id[..8.min(package_id.len())]);
        let title = loaded_title.clone().unwrap_or_else(|| fallback.clone());
        sqlx::query(
            r#"
            INSERT INTO local_examinations (package_id, title, version, schedule, readiness, status, content_sha256)
            VALUES (?1, ?2, ?3, ?4, 'ready', 'ready', ?5)
            ON CONFLICT (package_id) DO UPDATE SET
                title = CASE
                    WHEN ?6 IS NOT NULL THEN EXCLUDED.title
                    WHEN local_examinations.title = '' THEN EXCLUDED.title
                    WHEN local_examinations.title LIKE 'Examination %' THEN EXCLUDED.title
                    ELSE local_examinations.title
                END,
                version = EXCLUDED.version,
                schedule = EXCLUDED.schedule,
                content_sha256 = EXCLUDED.content_sha256,
                readiness = CASE
                    WHEN local_examinations.status = 'closed' THEN local_examinations.readiness
                    ELSE 'ready'
                END,
                updated_at = datetime('now')
            "#,
        )
        .bind(&package_id)
        .bind(&title)
        .bind(&version)
        .bind(&schedule)
        .bind(&sha)
        .bind(loaded_title.as_deref())
        .execute(pool)
        .await?;
        n += 1;
    }
    Ok(n)
}

fn resolve_package_file(path: &str, package_id: &str) -> Option<std::path::PathBuf> {
    use std::path::{Path, PathBuf};
    let stored = PathBuf::from(path);
    if stored.is_file() {
        return Some(stored);
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    if stored.is_relative() {
        if let Ok(cwd) = std::env::current_dir() {
            candidates.push(cwd.join(&stored));
        }
    }
    // Prefer the configured sync data dir when relative paths were saved under another cwd.
    for key in ["SYNC_DATA_DIR", "CENTRE_SYNC_DATA_DIR"] {
        if let Ok(dir) = std::env::var(key) {
            candidates.push(
                Path::new(&dir)
                    .join("packages")
                    .join(format!("{package_id}.json")),
            );
        }
    }
    candidates.push(PathBuf::from("data/sync/packages").join(format!("{package_id}.json")));
    candidates.push(PathBuf::from("./data/sync/packages").join(format!("{package_id}.json")));
    candidates.into_iter().find(|p| p.is_file())
}

async fn load_package_json(package_id: &str, pool: &SqlitePool) -> Option<Value> {
    let path: Option<(String,)> =
        sqlx::query_as("SELECT path FROM sync_packages WHERE package_id = ?1")
            .bind(package_id)
            .fetch_optional(pool)
            .await
            .ok()
            .flatten();
    let stored = path?.0;
    let file = resolve_package_file(&stored, package_id)?;
    centre_sync::read_package_json(&file).ok()
}

fn title_from_package_value(v: &Value) -> Option<String> {
    v.get("title")
        .and_then(|t| t.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            v.pointer("/examination/title")
                .and_then(|t| t.as_str())
                .map(|s| s.to_string())
        })
        .filter(|s| !s.trim().is_empty())
}

fn schedule_from_package(bundle: &Value) -> Value {
    let attempt_limit = bundle
        .get("attempt_limit")
        .and_then(|v| v.as_i64())
        .filter(|n| *n > 0)
        .unwrap_or(1);
    json!({
        "attempt_limit": attempt_limit,
        "duration_minutes": bundle.get("duration_minutes").cloned().unwrap_or(Value::Null),
        "starts_at": bundle.get("starts_at").cloned().unwrap_or(Value::Null),
        "ends_at": bundle.get("ends_at").cloned().unwrap_or(Value::Null),
    })
}

pub async fn list_exams(pool: &SqlitePool) -> Result<Vec<LocalExam>> {
    let _ = sync_exams_from_packages(pool).await;
    let rows = sqlx::query_as::<_, (String, String, String, Value, String, String, String)>(
        "SELECT package_id, title, version, schedule, readiness, status, content_sha256
         FROM local_examinations ORDER BY updated_at DESC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(package_id, title, version, schedule, readiness, status, content_sha256)| LocalExam {
                package_id,
                title,
                version,
                schedule,
                readiness,
                status,
                content_sha256,
            },
        )
        .collect())
}

pub async fn set_exam_readiness(
    pool: &SqlitePool,
    package_id: &str,
    readiness: &str,
) -> Result<LocalExam> {
    let allowed = ["ready", "blocked", "in_progress", "closed"];
    if !allowed.contains(&readiness) {
        bail!("invalid readiness `{readiness}`");
    }
    sqlx::query(
        "UPDATE local_examinations SET readiness = ?2, status = ?2, updated_at = datetime('now') WHERE package_id = ?1",
    )
    .bind(package_id)
    .bind(readiness)
    .execute(pool)
    .await?;
    list_exams(pool)
        .await?
        .into_iter()
        .find(|e| e.package_id == package_id)
        .ok_or_else(|| anyhow::anyhow!("exam not found"))
}

pub async fn list_active_exams(pool: &SqlitePool) -> Result<Vec<LocalExam>> {
    Ok(list_exams(pool)
        .await?
        .into_iter()
        .filter(|e| e.readiness == "ready" || e.readiness == "in_progress")
        .collect())
}

pub async fn register_workstation(
    pool: &SqlitePool,
    device_id: &str,
    display_name: Option<String>,
    ip: Option<String>,
    client_version: Option<String>,
) -> Result<Workstation> {
    let existing: Option<(Uuid,)> =
        sqlx::query_as("SELECT id FROM workstations WHERE device_id = ?1")
            .bind(device_id)
            .fetch_optional(pool)
            .await?;
    let id = existing.map(|r| r.0).unwrap_or_else(Uuid::new_v4);
    let name = display_name.unwrap_or_else(|| format!("PC-{device_id}"));
    sqlx::query(
        r#"
        INSERT INTO workstations (id, device_id, display_name, ip, client_version, status, last_seen_at, updated_at)
        VALUES (?1, ?2, ?3, ?4, ?5, 'online', datetime('now'), datetime('now'))
        ON CONFLICT (device_id) DO UPDATE SET
            display_name = EXCLUDED.display_name,
            ip = COALESCE(EXCLUDED.ip, workstations.ip),
            client_version = COALESCE(EXCLUDED.client_version, workstations.client_version),
            status = 'online',
            last_seen_at = datetime('now'),
            updated_at = datetime('now')
        "#,
    )
    .bind(id)
    .bind(device_id)
    .bind(&name)
    .bind(&ip)
    .bind(&client_version)
    .execute(pool)
    .await?;
    get_workstation_by_device(pool, device_id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("workstation missing after register"))
}

pub async fn heartbeat_workstation(
    pool: &SqlitePool,
    device_id: &str,
    ip: Option<String>,
    client_version: Option<String>,
    health: Option<Value>,
) -> Result<Workstation> {
    let health = health.unwrap_or_else(|| json!({}));
    let n = sqlx::query(
        r#"
        UPDATE workstations SET
            ip = COALESCE(?2, ip),
            client_version = COALESCE(?3, client_version),
            health = ?4,
            status = CASE
                WHEN current_candidate_number IS NOT NULL
                     AND trim(current_candidate_number) <> '' THEN 'busy'
                ELSE 'online'
            END,
            last_seen_at = datetime('now'),
            updated_at = datetime('now')
        WHERE device_id = ?1
        "#,
    )
    .bind(device_id)
    .bind(&ip)
    .bind(&client_version)
    .bind(&health)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return register_workstation(pool, device_id, None, ip, client_version).await;
    }
    get_workstation_by_device(pool, device_id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("workstation missing after heartbeat"))
}

pub async fn set_workstation_occupancy(
    pool: &SqlitePool,
    device_id: &str,
    candidate_number: &str,
    candidate_name: &str,
    package_id: Option<&str>,
) -> Result<()> {
    let number = candidate_number.trim();
    if number.is_empty() {
        return Ok(());
    }
    let name = candidate_name.trim();
    let n = sqlx::query(
        r#"
        UPDATE workstations SET
            current_candidate_number = ?2,
            current_candidate_name = ?3,
            current_package_id = ?4,
            status = 'busy',
            last_seen_at = datetime('now'),
            updated_at = datetime('now')
        WHERE device_id = ?1
        "#,
    )
    .bind(device_id)
    .bind(number)
    .bind(if name.is_empty() { number } else { name })
    .bind(package_id)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        // Soft-register then retry once.
        let _ = register_workstation(pool, device_id, None, None, None).await?;
        sqlx::query(
            r#"
            UPDATE workstations SET
                current_candidate_number = ?2,
                current_candidate_name = ?3,
                current_package_id = ?4,
                status = 'busy',
                last_seen_at = datetime('now'),
                updated_at = datetime('now')
            WHERE device_id = ?1
            "#,
        )
        .bind(device_id)
        .bind(number)
        .bind(if name.is_empty() { number } else { name })
        .bind(package_id)
        .execute(pool)
        .await?;
    }
    Ok(())
}

pub async fn clear_workstation_occupancy(pool: &SqlitePool, device_id: &str) -> Result<()> {
    sqlx::query(
        r#"
        UPDATE workstations SET
            current_candidate_number = NULL,
            current_candidate_name = NULL,
            current_package_id = NULL,
            status = CASE
                WHEN last_seen_at IS NOT NULL
                     AND last_seen_at >= datetime('now', '-90 seconds') THEN 'online'
                ELSE 'offline'
            END,
            updated_at = datetime('now')
        WHERE device_id = ?1
        "#,
    )
    .bind(device_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_workstations(pool: &SqlitePool) -> Result<Vec<Workstation>> {
    // Mark stale (>90s) as offline and clear stale occupancy.
    let _ = sqlx::query(
        r#"
        UPDATE workstations SET
            status = 'offline',
            current_candidate_number = NULL,
            current_candidate_name = NULL,
            current_package_id = NULL,
            updated_at = datetime('now')
        WHERE status IN ('online', 'busy')
          AND (last_seen_at IS NULL OR last_seen_at < datetime('now', '-90 seconds'))
        "#,
    )
    .execute(pool)
    .await;
    let rows = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            String,
            Option<String>,
            Option<String>,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Value,
        ),
    >(
        "SELECT id, device_id, display_name, ip, client_version, status,
                last_seen_at, assigned_exam_id,
                current_candidate_number, current_candidate_name, current_package_id,
                health
         FROM workstations ORDER BY display_name",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(
                id,
                device_id,
                display_name,
                ip,
                client_version,
                status,
                last_seen_at,
                assigned_exam_id,
                current_candidate_number,
                current_candidate_name,
                current_package_id,
                health,
            )| Workstation {
                id,
                device_id,
                display_name,
                ip,
                client_version,
                status,
                last_seen_at,
                assigned_exam_id,
                current_candidate_number,
                current_candidate_name,
                current_package_id,
                health,
            },
        )
        .collect())
}

pub async fn get_workstation_by_device(
    pool: &SqlitePool,
    device_id: &str,
) -> Result<Option<Workstation>> {
    Ok(list_workstations(pool)
        .await?
        .into_iter()
        .find(|w| w.device_id == device_id))
}

pub async fn assign_workstation(
    pool: &SqlitePool,
    workstation_id: Uuid,
    exam_id: Option<String>,
) -> Result<Workstation> {
    sqlx::query(
        "UPDATE workstations SET assigned_exam_id = ?2, updated_at = datetime('now') WHERE id = ?1",
    )
    .bind(workstation_id)
    .bind(&exam_id)
    .execute(pool)
    .await?;
    list_workstations(pool)
        .await?
        .into_iter()
        .find(|w| w.id == workstation_id)
        .ok_or_else(|| anyhow::anyhow!("workstation not found"))
}

pub async fn check_in(
    pool: &SqlitePool,
    exam_id: &str,
    candidate_number: &str,
    candidate_name: &str,
    method: &str,
    camera_status: Option<&str>,
    fingerprint_status: Option<&str>,
    evidence_uri: Option<&str>,
) -> Result<AttendanceRecord> {
    let id = Uuid::new_v4();
    let method = if method.is_empty() { "manual" } else { method };
    let cam = camera_status.unwrap_or("not_checked");
    let fp = fingerprint_status.unwrap_or("not_checked");
    let result = sqlx::query(
        r#"
        INSERT INTO attendance_records
            (id, exam_id, candidate_number, candidate_name, method, camera_status, fingerprint_status, evidence_uri)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
        "#,
    )
    .bind(id)
    .bind(exam_id)
    .bind(candidate_number)
    .bind(candidate_name)
    .bind(method)
    .bind(cam)
    .bind(fp)
    .bind(evidence_uri)
    .execute(pool)
    .await;

    match result {
        Ok(_) => {}
        Err(e) if e.to_string().contains("unique") || e.to_string().contains("duplicate") => {
            bail!("already_checked_in");
        }
        Err(e) => return Err(e.into()),
    }

    Ok(AttendanceRecord {
        id,
        exam_id: exam_id.into(),
        candidate_number: candidate_number.into(),
        candidate_name: candidate_name.into(),
        checked_in_at: Utc::now().to_rfc3339(),
        method: method.into(),
        camera_status: cam.into(),
        fingerprint_status: fp.into(),
        evidence_uri: evidence_uri.map(|s| s.to_string()),
    })
}

pub async fn find_attendance(
    pool: &SqlitePool,
    exam_id: &str,
    candidate_number: &str,
) -> Result<Option<AttendanceRecord>> {
    let row: Option<(
        Uuid,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        Option<String>,
    )> = sqlx::query_as(
        r#"
        SELECT id, exam_id, candidate_number, candidate_name, checked_in_at,
               method, camera_status, fingerprint_status, evidence_uri
        FROM attendance_records
        WHERE exam_id = ?1 AND lower(candidate_number) = lower(?2)
        LIMIT 1
        "#,
    )
    .bind(exam_id)
    .bind(candidate_number.trim())
    .fetch_optional(pool)
    .await?;
    Ok(row.map(
        |(
            id,
            exam_id,
            candidate_number,
            candidate_name,
            checked_in_at,
            method,
            camera_status,
            fingerprint_status,
            evidence_uri,
        )| AttendanceRecord {
            id,
            exam_id,
            candidate_number,
            candidate_name,
            checked_in_at,
            method,
            camera_status,
            fingerprint_status,
            evidence_uri,
        },
    ))
}

fn merge_evidence_uris(existing: Option<&str>, next: Option<&str>) -> Option<String> {
    let Some(next) = next.map(str::trim).filter(|s| !s.is_empty()) else {
        return existing.map(|s| s.to_string());
    };
    let mut paths: Vec<String> = match existing.map(str::trim).filter(|s| !s.is_empty()) {
        Some(raw) => {
            if let Ok(Value::Array(items)) = serde_json::from_str::<Value>(raw) {
                items
                    .into_iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            } else {
                vec![raw.to_string()]
            }
        }
        None => Vec::new(),
    };
    if !paths.iter().any(|p| p == next) {
        paths.push(next.to_string());
    }
    Some(Value::Array(paths.into_iter().map(Value::String).collect()).to_string())
}

/// Refresh camera evidence on an existing check-in (appends photo paths).
pub async fn update_attendance_camera(
    pool: &SqlitePool,
    exam_id: &str,
    candidate_number: &str,
    camera_status: &str,
    evidence_uri: Option<&str>,
) -> Result<Option<AttendanceRecord>> {
    let existing = find_attendance(pool, exam_id, candidate_number).await?;
    let Some(rec) = existing else {
        return Ok(None);
    };
    let merged = merge_evidence_uris(rec.evidence_uri.as_deref(), evidence_uri);
    let result = sqlx::query(
        r#"
        UPDATE attendance_records
        SET camera_status = ?3,
            evidence_uri = COALESCE(?4, evidence_uri),
            method = CASE WHEN method = 'manual' THEN 'webcam' ELSE method END
        WHERE exam_id = ?1 AND lower(candidate_number) = lower(?2)
        "#,
    )
    .bind(exam_id)
    .bind(candidate_number.trim())
    .bind(camera_status)
    .bind(merged.as_deref())
    .execute(pool)
    .await?;
    if result.rows_affected() == 0 {
        return Ok(None);
    }
    find_attendance(pool, exam_id, candidate_number).await
}

/// Centre feature flags (Manager-editable).
pub async fn get_centre_setting_bool(pool: &SqlitePool, key: &str, default: bool) -> Result<bool> {
    let row: Option<(Value,)> = sqlx::query_as("SELECT value FROM centre_settings WHERE key = ?1")
        .bind(key)
        .fetch_optional(pool)
        .await?;
    Ok(row.and_then(|(v,)| v.as_bool()).unwrap_or(default))
}

pub async fn put_centre_setting_bool(pool: &SqlitePool, key: &str, value: bool) -> Result<()> {
    sqlx::query(
        r#"
        INSERT INTO centre_settings (key, value, updated_at)
        VALUES (?1, ?2, datetime('now'))
        ON CONFLICT (key) DO UPDATE SET
            value = EXCLUDED.value,
            updated_at = datetime('now')
        "#,
    )
    .bind(key)
    .bind(json!(value))
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn attendance_camera_enabled(pool: &SqlitePool) -> Result<bool> {
    get_centre_setting_bool(pool, "attendance_camera_enabled", true).await
}

pub async fn exam_fullscreen_enabled(pool: &SqlitePool) -> Result<bool> {
    get_centre_setting_bool(pool, "exam_fullscreen_enabled", true).await
}

pub async fn centre_config_for_candidate(pool: &SqlitePool) -> Result<Value> {
    Ok(json!({
        "attendance_camera_enabled": attendance_camera_enabled(pool).await?,
        "exam_fullscreen_enabled": exam_fullscreen_enabled(pool).await?,
    }))
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReconcileResult {
    pub offered: Vec<String>,
    pub removed: Vec<String>,
    pub kept: Vec<String>,
}

/// Keep only packages Cloud currently offers. Deletes stale sync packages (cascades exams + rosters).
pub async fn reconcile_packages_to_offer(
    pool: &SqlitePool,
    offered: &[String],
) -> Result<ReconcileResult> {
    let rows = sqlx::query_as::<_, (String, String)>(
        "SELECT package_id, path FROM sync_packages ORDER BY package_id",
    )
    .fetch_all(pool)
    .await
    .context("list sync packages for reconcile")?;

    let offered_set: std::collections::HashSet<&str> = offered.iter().map(String::as_str).collect();
    let mut result = ReconcileResult {
        offered: offered.to_vec(),
        ..Default::default()
    };

    for (package_id, path) in rows {
        if offered_set.contains(package_id.as_str()) {
            result.kept.push(package_id);
            continue;
        }
        sqlx::query("DELETE FROM sync_packages WHERE package_id = ?1")
            .bind(&package_id)
            .execute(pool)
            .await
            .with_context(|| format!("delete stale package {package_id}"))?;
        if !path.is_empty() {
            let p = std::path::Path::new(&path);
            if p.is_file() {
                let _ = std::fs::remove_file(p);
            }
        }
        result.removed.push(package_id);
    }
    Ok(result)
}

pub async fn replace_exam_roster(
    pool: &SqlitePool,
    package_id: &str,
    roster: &Value,
) -> Result<u64> {
    let candidates = roster
        .get("candidates")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let mut tx = pool.begin().await.context("begin roster tx")?;
    sqlx::query("DELETE FROM local_exam_candidates WHERE package_id = ?1")
        .bind(package_id)
        .execute(&mut *tx)
        .await?;
    let mut n = 0u64;
    for row in candidates {
        let number = row
            .get("candidate_number")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        if number.is_empty() {
            continue;
        }
        let name = row
            .get("full_name")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .or_else(|| {
                let first = row.get("first_name").and_then(|v| v.as_str()).unwrap_or("");
                let last = row.get("last_name").and_then(|v| v.as_str()).unwrap_or("");
                let joined = format!("{first} {last}").trim().to_string();
                if joined.is_empty() {
                    None
                } else {
                    Some(joined)
                }
            })
            .unwrap_or_default();
        let candidate_id = row
            .get("candidate_id")
            .map(|v| match v {
                Value::String(s) => s.clone(),
                other => other.to_string().trim_matches('"').to_string(),
            })
            .filter(|s| !s.is_empty() && s != "null");
        let registration_id = row
            .get("registration_id")
            .map(|v| match v {
                Value::String(s) => s.clone(),
                other => other.to_string().trim_matches('"').to_string(),
            })
            .filter(|s| !s.is_empty() && s != "null");
        let status = row
            .get("registration_status")
            .and_then(|v| v.as_str())
            .unwrap_or("registered");
        sqlx::query(
            r#"
            INSERT INTO local_exam_candidates
                (package_id, candidate_number, candidate_name, candidate_id, registration_id, registration_status, meta, synced_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, datetime('now'))
            "#,
        )
        .bind(package_id)
        .bind(number)
        .bind(&name)
        .bind(candidate_id)
        .bind(registration_id)
        .bind(status)
        .bind(sqlx::types::Json(row.clone()))
        .execute(&mut *tx)
        .await?;
        n += 1;
    }
    tx.commit().await?;
    Ok(n)
}

/// Programme/level labels stored either as a code, a "CODE · Name" string, or `{code,name}`.
fn roster_label(meta: &Value, code_key: &str, name_key: &str, field: &str) -> Option<String> {
    fn kept(value: Option<&str>) -> Option<String> {
        value
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    }
    fn first_segment(value: &str) -> String {
        value
            .split(" · ")
            .next()
            .unwrap_or(value)
            .trim()
            .to_string()
    }
    if let Some(code) = kept(meta.get(code_key).and_then(|v| v.as_str())) {
        return Some(code);
    }
    if let Some(text) = meta.get(field).and_then(|v| v.as_str()) {
        let segment = first_segment(text);
        if !segment.is_empty() {
            return Some(segment);
        }
    }
    if let Some(text) = meta.get(name_key).and_then(|v| v.as_str()) {
        let segment = first_segment(text);
        if !segment.is_empty() {
            return Some(segment);
        }
    }
    let object = meta.get(field).and_then(|v| v.as_object());
    if let Some(code) = object.and_then(|obj| kept(obj.get("code").and_then(|v| v.as_str()))) {
        return Some(code);
    }
    object.and_then(|obj| kept(obj.get("name").and_then(|v| v.as_str())))
}

pub async fn list_exam_candidates(
    pool: &SqlitePool,
    package_id: &str,
) -> Result<Vec<ExamCandidate>> {
    let rows = sqlx::query_as::<
        _,
        (
            String,
            String,
            String,
            Option<String>,
            Value,
            String,
            bool,
            Option<String>,
            bool,
            i32,
            Option<String>,
            Option<String>,
        ),
    >(
        r#"
        SELECT c.package_id, c.candidate_number, c.candidate_name, c.candidate_id,
               c.meta,
               c.registration_status,
               EXISTS(
                   SELECT 1 FROM attendance_records a
                   WHERE a.exam_id = c.package_id AND a.candidate_number = c.candidate_number
               ) AS checked_in,
               s.status,
               COALESCE(s.locked, 0) AS locked,
               COALESCE(s.extra_minutes, 0) AS extra_minutes,
               s.started_at,
               s.ended_at
        FROM local_exam_candidates c
        LEFT JOIN candidate_sessions s
          ON s.package_id = c.package_id AND s.candidate_number = c.candidate_number
        WHERE c.package_id = ?1
        ORDER BY c.candidate_number
        "#,
    )
    .bind(package_id)
    .fetch_all(pool)
    .await
    .context("list exam candidates")?;
    Ok(rows
        .into_iter()
        .map(
            |(
                package_id,
                candidate_number,
                candidate_name,
                candidate_id,
                meta,
                registration_status,
                checked_in,
                attempt_status,
                locked,
                extra_minutes,
                started_at,
                ended_at,
            )| ExamCandidate {
                package_id,
                candidate_number,
                candidate_name,
                candidate_id,
                programme: roster_label(&meta, "programme_code", "programme_name", "programme"),
                level: roster_label(&meta, "level_code", "level_name", "level"),
                registration_status,
                checked_in,
                attempt_status,
                locked,
                extra_minutes,
                started_at,
                ended_at,
            },
        )
        .collect())
}

async fn roster_candidate_exists(
    pool: &SqlitePool,
    package_id: &str,
    candidate_number: &str,
) -> Result<bool> {
    let row: Option<(String,)> = sqlx::query_as(
        "SELECT candidate_number FROM local_exam_candidates
         WHERE package_id = ?1 AND candidate_number = ?2",
    )
    .bind(package_id)
    .bind(candidate_number)
    .fetch_optional(pool)
    .await
    .context("lookup roster candidate")?;
    Ok(row.is_some())
}

async fn load_candidate_session(
    pool: &SqlitePool,
    package_id: &str,
    candidate_number: &str,
) -> Result<Option<CandidateSession>> {
    let row = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            String,
            String,
            bool,
            i32,
            Option<String>,
            Option<String>,
            Option<String>,
            String,
        ),
    >(
        r#"
        SELECT id, package_id, candidate_number, status, locked, extra_minutes,
               started_at, ended_at, last_action, updated_at
        FROM candidate_sessions
        WHERE package_id = ?1 AND candidate_number = ?2
        "#,
    )
    .bind(package_id)
    .bind(candidate_number)
    .fetch_optional(pool)
    .await
    .context("load candidate session")?;
    Ok(row.map(
        |(
            id,
            package_id,
            candidate_number,
            status,
            locked,
            extra_minutes,
            started_at,
            ended_at,
            last_action,
            updated_at,
        )| CandidateSession {
            id,
            package_id,
            candidate_number,
            status,
            locked,
            extra_minutes,
            started_at,
            ended_at,
            last_action,
            updated_at,
        },
    ))
}

fn is_live_attempt(status: &str, locked: bool) -> bool {
    locked || matches!(status, "in_progress" | "locked")
}

/// Apply an exam-day invigilator action for one rostered candidate.
pub async fn apply_candidate_session_action(
    pool: &SqlitePool,
    package_id: &str,
    candidate_number: &str,
    action: CandidateSessionAction,
    extra_minutes: Option<i32>,
    note: Option<&str>,
) -> Result<CandidateSession> {
    if !roster_candidate_exists(pool, package_id, candidate_number).await? {
        bail!("Candidate is not on this exam roster.");
    }

    let existing = load_candidate_session(pool, package_id, candidate_number).await?;
    let now = Utc::now();
    let action_name = action.as_str();
    let note = note.map(str::trim).filter(|s| !s.is_empty());

    match action {
        CandidateSessionAction::End | CandidateSessionAction::Submit => {
            let terminal_status = match action {
                CandidateSessionAction::Submit => "submitted",
                _ => "ended",
            };
            let Some(session) = existing else {
                bail!("No active attempt to end for this candidate.");
            };
            // Idempotent: already submitted/ended is fine for candidate re-submit.
            if is_terminal_attempt(&session.status) {
                if action == CandidateSessionAction::Submit && session.status == "ended" {
                    sqlx::query(
                        r#"
                        UPDATE candidate_sessions SET
                            status = 'submitted',
                            locked = 0,
                            ended_at = COALESCE(ended_at, ?3),
                            last_action = ?4,
                            note = COALESCE(?5, note),
                            last_action_at = ?3,
                            updated_at = ?3
                        WHERE package_id = ?1 AND candidate_number = ?2
                        "#,
                    )
                    .bind(package_id)
                    .bind(candidate_number)
                    .bind(now)
                    .bind(action_name)
                    .bind(note)
                    .execute(pool)
                    .await?;
                }
            } else {
                if !is_live_attempt(&session.status, session.locked) {
                    bail!("Candidate is not in a live attempt.");
                }
                sqlx::query(
                    r#"
                    UPDATE candidate_sessions SET
                        status = ?3,
                        locked = 0,
                        ended_at = ?4,
                        last_action = ?5,
                        note = COALESCE(?6, note),
                        last_action_at = ?4,
                        updated_at = ?4
                    WHERE package_id = ?1 AND candidate_number = ?2
                    "#,
                )
                .bind(package_id)
                .bind(candidate_number)
                .bind(terminal_status)
                .bind(now)
                .bind(action_name)
                .bind(note)
                .execute(pool)
                .await?;
            }
        }
        CandidateSessionAction::Restart => {
            let Some(session) = existing else {
                bail!("No attempt to restart for this candidate.");
            };
            if session.status == "not_started" && !session.locked {
                bail!("Candidate has not started an attempt yet.");
            }
            sqlx::query(
                r#"
                UPDATE candidate_sessions SET
                    status = 'not_started',
                    locked = 0,
                    extra_minutes = 0,
                    started_at = NULL,
                    ended_at = NULL,
                    last_action = ?3,
                    note = COALESCE(?4, note),
                    last_action_at = ?5,
                    updated_at = ?5
                WHERE package_id = ?1 AND candidate_number = ?2
                "#,
            )
            .bind(package_id)
            .bind(candidate_number)
            .bind(action_name)
            .bind(note)
            .bind(now)
            .execute(pool)
            .await?;
            // Drop local draft/submit rows so the attempt gate no longer treats this
            // sitting as exhausted. Outbound "To send" / already-pushed results stay.
            clear_candidate_local_attempt_evidence(pool, package_id, candidate_number).await?;
            let _ = session;
        }
        CandidateSessionAction::AdjustTime => {
            let minutes = extra_minutes
                .ok_or_else(|| anyhow::anyhow!("Minutes are required to adjust time."))?;
            if minutes == 0 {
                bail!("Enter a non-zero number of minutes.");
            }
            if !(-180..=180).contains(&minutes) {
                bail!("Minutes must be between -180 and 180.");
            }
            let Some(session) = existing else {
                bail!("No active attempt to adjust time for.");
            };
            if !is_live_attempt(&session.status, session.locked) {
                bail!("Candidate is not in a live attempt.");
            }
            sqlx::query(
                r#"
                UPDATE candidate_sessions SET
                    extra_minutes = extra_minutes + ?3,
                    last_action = ?4,
                    note = COALESCE(?5, note),
                    last_action_at = ?6,
                    updated_at = ?6
                WHERE package_id = ?1 AND candidate_number = ?2
                "#,
            )
            .bind(package_id)
            .bind(candidate_number)
            .bind(minutes)
            .bind(action_name)
            .bind(note)
            .bind(now)
            .execute(pool)
            .await?;
        }
        CandidateSessionAction::Unlock => {
            if let Some(session) = existing {
                // Unlock only releases a lock — never reopen an ended attempt.
                // Invigilators must use Restart to grant another sitting.
                let next_status = if session.locked || session.status == "locked" {
                    if is_terminal_attempt(&session.status) {
                        session.status.as_str()
                    } else {
                        "in_progress"
                    }
                } else {
                    session.status.as_str()
                };
                sqlx::query(
                    r#"
                    UPDATE candidate_sessions SET
                        status = ?3,
                        locked = 0,
                        last_action = ?4,
                        note = COALESCE(?5, note),
                        last_action_at = ?6,
                        updated_at = ?6
                    WHERE package_id = ?1 AND candidate_number = ?2
                    "#,
                )
                .bind(package_id)
                .bind(candidate_number)
                .bind(next_status)
                .bind(action_name)
                .bind(note)
                .bind(now)
                .execute(pool)
                .await?;
            } else {
                // No session yet — release/prepare the seat so the candidate can join again.
                let id = Uuid::new_v4();
                sqlx::query(
                    r#"
                    INSERT INTO candidate_sessions
                        (id, package_id, candidate_number, status, locked, extra_minutes,
                         last_action, note, last_action_at, created_at, updated_at)
                    VALUES (?1, ?2, ?3, 'not_started', 0, 0, ?4, ?5, ?6, ?6, ?6)
                    "#,
                )
                .bind(id)
                .bind(package_id)
                .bind(candidate_number)
                .bind(action_name)
                .bind(note)
                .bind(now)
                .execute(pool)
                .await?;
            }
        }
    }

    load_candidate_session(pool, package_id, candidate_number)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Session missing after action."))
}

fn is_terminal_attempt(status: &str) -> bool {
    matches!(status, "ended" | "submitted")
}

/// Clear local draft/submit evidence for one candidate on a package.
/// Does **not** touch `sync_outbound_events` (queued Cloud results stay sendable).
pub async fn clear_candidate_local_attempt_evidence(
    pool: &SqlitePool,
    package_id: &str,
    candidate_number: &str,
) -> Result<()> {
    sqlx::query(
        r#"
        DELETE FROM candidate_answer_events
        WHERE package_id = ?1 AND candidate_number = ?2
        "#,
    )
    .bind(package_id)
    .bind(candidate_number.trim())
    .execute(pool)
    .await?;
    Ok(())
}

/// Wipe local sessions + answer events for a package so candidates can sit again
/// after an intentional redownload. Leaves outbound queue intact.
pub async fn clear_package_local_attempt_evidence(
    pool: &SqlitePool,
    package_id: &str,
) -> Result<()> {
    sqlx::query("DELETE FROM candidate_answer_events WHERE package_id = ?1")
        .bind(package_id)
        .execute(pool)
        .await?;
    sqlx::query("DELETE FROM candidate_sessions WHERE package_id = ?1")
        .bind(package_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Clear attempt evidence for every local examination package.
pub async fn clear_all_local_attempt_evidence(pool: &SqlitePool) -> Result<u32> {
    let ids: Vec<(String,)> =
        sqlx::query_as("SELECT package_id FROM local_examinations ORDER BY package_id")
            .fetch_all(pool)
            .await?;
    for (package_id,) in &ids {
        clear_package_local_attempt_evidence(pool, package_id).await?;
    }
    Ok(ids.len() as u32)
}

/// How many completed attempts this candidate has used on the package.
pub async fn count_completed_attempts(
    pool: &SqlitePool,
    package_id: &str,
    candidate_number: &str,
) -> Result<i32> {
    let submits: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) FROM candidate_answer_events
        WHERE package_id = ?1
          AND candidate_number = ?2
          AND event_kind = 'submit'
        "#,
    )
    .bind(package_id)
    .bind(candidate_number.trim())
    .fetch_one(pool)
    .await
    .unwrap_or((0,));
    let mut used = submits.0 as i32;
    if let Some(session) = load_candidate_session(pool, package_id, candidate_number).await? {
        // Invigilator End (no submit row) still consumes an attempt.
        if is_terminal_attempt(&session.status) {
            used = used.max(1);
        }
    }
    Ok(used)
}

/// Resolve attempt_limit from local schedule cache, else package JSON (default 1).
pub async fn package_attempt_limit(pool: &SqlitePool, package_id: &str) -> Result<i32> {
    let schedule: Option<(Value,)> =
        sqlx::query_as("SELECT schedule FROM local_examinations WHERE package_id = ?1")
            .bind(package_id)
            .fetch_optional(pool)
            .await?;
    if let Some((schedule,)) = schedule {
        if let Some(n) = schedule
            .get("attempt_limit")
            .and_then(|v| v.as_i64())
            .filter(|n| *n > 0)
        {
            return Ok(n as i32);
        }
    }
    let path: Option<(String,)> =
        sqlx::query_as("SELECT path FROM sync_packages WHERE package_id = ?1")
            .bind(package_id)
            .fetch_optional(pool)
            .await?;
    if let Some((stored,)) = path {
        if let Ok(bundle) = load_package_bundle(&stored, package_id) {
            if let Some(n) = bundle
                .get("attempt_limit")
                .and_then(|v| v.as_i64())
                .filter(|n| *n > 0)
            {
                return Ok(n as i32);
            }
        }
    }
    Ok(1)
}

#[derive(Debug, Clone, Serialize)]
pub struct AttemptGate {
    pub attempt_limit: i32,
    pub attempts_used: i32,
    pub attempt_status: Option<String>,
    pub locked: bool,
    pub can_start: bool,
    pub can_resume: bool,
    pub attempts_exhausted: bool,
}

pub async fn evaluate_candidate_attempt(
    pool: &SqlitePool,
    package_id: &str,
    candidate_number: &str,
    locked: bool,
    attempt_status: Option<&str>,
) -> Result<AttemptGate> {
    let attempt_limit = package_attempt_limit(pool, package_id).await?;
    let attempts_used = count_completed_attempts(pool, package_id, candidate_number).await?;
    let status = attempt_status.map(str::trim).filter(|s| !s.is_empty());
    let live = status.map(|s| is_live_attempt(s, locked)).unwrap_or(false);
    let terminal = status.map(is_terminal_attempt).unwrap_or(false);
    let attempts_exhausted = attempts_used >= attempt_limit || (terminal && attempt_limit <= 1);
    let can_resume = live && !locked;
    let can_start = !locked
        && !attempts_exhausted
        && (status.is_none()
            || matches!(status, Some("not_started"))
            || can_resume
            || (terminal && attempts_used < attempt_limit));
    Ok(AttemptGate {
        attempt_limit,
        attempts_used,
        attempt_status: status.map(str::to_string),
        locked,
        can_start,
        can_resume,
        attempts_exhausted,
    })
}

/// Mark a rostered candidate as in-progress for a new or resumed attempt.
/// Refuses to reopen ended/submitted sessions when attempt_limit is exhausted.
pub async fn ensure_live_candidate_session(
    pool: &SqlitePool,
    package_id: &str,
    candidate_number: &str,
) -> Result<CandidateSession> {
    if !roster_candidate_exists(pool, package_id, candidate_number).await? {
        bail!("Candidate is not on this exam roster.");
    }
    if let Some(existing) = load_candidate_session(pool, package_id, candidate_number).await? {
        if is_live_attempt(&existing.status, existing.locked) {
            return Ok(existing);
        }
        if existing.locked || existing.status == "locked" {
            bail!("This seat is locked. Ask an invigilator to unlock.");
        }
        if is_terminal_attempt(&existing.status) {
            let gate = evaluate_candidate_attempt(
                pool,
                package_id,
                candidate_number,
                existing.locked,
                Some(&existing.status),
            )
            .await?;
            if gate.attempts_exhausted || !gate.can_start {
                bail!(
                    "This examination allows {} attempt(s). Your attempt is already complete.",
                    gate.attempt_limit
                );
            }
            // Remaining attempts (limit > 1): open a fresh live attempt.
        } else if existing.status != "not_started" {
            // Unknown non-live status — only allow from not_started.
            bail!(
                "Cannot start examination from status `{}`.",
                existing.status
            );
        }

        let now = Utc::now();
        sqlx::query(
            r#"
            UPDATE candidate_sessions SET
                status = 'in_progress',
                locked = 0,
                started_at = ?3,
                ended_at = NULL,
                last_action = 'start',
                last_action_at = ?3,
                updated_at = ?3
            WHERE package_id = ?1 AND candidate_number = ?2
            "#,
        )
        .bind(package_id)
        .bind(candidate_number)
        .bind(now)
        .execute(pool)
        .await?;
    } else {
        let now = Utc::now();
        let id = Uuid::new_v4();
        sqlx::query(
            r#"
            INSERT INTO candidate_sessions
                (id, package_id, candidate_number, status, locked, extra_minutes,
                 started_at, last_action, last_action_at, created_at, updated_at)
            VALUES (?1, ?2, ?3, 'in_progress', 0, 0, ?4, 'start', ?4, ?4, ?4)
            "#,
        )
        .bind(id)
        .bind(package_id)
        .bind(candidate_number)
        .bind(now)
        .execute(pool)
        .await?;
    }
    load_candidate_session(pool, package_id, candidate_number)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Session missing after start."))
}

pub async fn list_attendance(
    pool: &SqlitePool,
    exam_id: Option<&str>,
) -> Result<Vec<AttendanceRecord>> {
    let rows = if let Some(exam_id) = exam_id {
        sqlx::query_as::<
            _,
            (
                Uuid,
                String,
                String,
                String,
                String,
                String,
                String,
                String,
                Option<String>,
            ),
        >(
            "SELECT id, exam_id, candidate_number, candidate_name, checked_in_at,
                    method, camera_status, fingerprint_status, evidence_uri
             FROM attendance_records WHERE exam_id = ?1 ORDER BY checked_in_at DESC",
        )
        .bind(exam_id)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT id, exam_id, candidate_number, candidate_name, checked_in_at,
                    method, camera_status, fingerprint_status, evidence_uri
             FROM attendance_records ORDER BY checked_in_at DESC LIMIT 200",
        )
        .fetch_all(pool)
        .await?
    };
    Ok(rows
        .into_iter()
        .map(
            |(
                id,
                exam_id,
                candidate_number,
                candidate_name,
                checked_in_at,
                method,
                camera_status,
                fingerprint_status,
                evidence_uri,
            )| AttendanceRecord {
                id,
                exam_id,
                candidate_number,
                candidate_name,
                checked_in_at,
                method,
                camera_status,
                fingerprint_status,
                evidence_uri,
            },
        )
        .collect())
}

pub async fn attendance_today_count(pool: &SqlitePool) -> Result<i64> {
    let (n,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM attendance_records WHERE date(checked_in_at) = date('now')",
    )
    .fetch_one(pool)
    .await?;
    Ok(n)
}

pub async fn open_incidents_count(pool: &SqlitePool) -> Result<i64> {
    let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM exam_incidents WHERE status = 'open'")
        .fetch_one(pool)
        .await?;
    Ok(n)
}

pub async fn candidates_writing_count(pool: &SqlitePool) -> Result<i64> {
    let (n,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM candidate_sessions WHERE status = 'in_progress'")
            .fetch_one(pool)
            .await?;
    Ok(n)
}

pub async fn completed_today_count(pool: &SqlitePool) -> Result<i64> {
    let (n,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM candidate_sessions
         WHERE status IN ('submitted', 'ended')
           AND ended_at IS NOT NULL
           AND date(ended_at) = date('now')",
    )
    .fetch_one(pool)
    .await?;
    Ok(n)
}

fn map_incident_row(
    id: Uuid,
    package_id: String,
    candidate_number: Option<String>,
    workstation_id: Option<Uuid>,
    category: String,
    description: Option<String>,
    evidence_uri: Option<String>,
    recorded_by: Option<String>,
    status: String,
    resolution_notes: Option<String>,
    resolved_by: Option<String>,
    resolved_at: Option<String>,
    created_at: String,
) -> IncidentRecord {
    IncidentRecord {
        id,
        package_id,
        candidate_number,
        workstation_id,
        category,
        description,
        evidence_uri,
        recorded_by,
        status,
        resolution_notes,
        resolved_by,
        resolved_at,
        created_at,
    }
}

pub async fn list_incidents(
    pool: &SqlitePool,
    package_id: Option<&str>,
    status: Option<&str>,
) -> Result<Vec<IncidentRecord>> {
    let rows = if let Some(pkg) = package_id.filter(|s| !s.is_empty()) {
        if let Some(st) = status.filter(|s| !s.is_empty()) {
            sqlx::query_as::<
                _,
                (
                    Uuid,
                    String,
                    Option<String>,
                    Option<Uuid>,
                    String,
                    Option<String>,
                    Option<String>,
                    Option<String>,
                    String,
                    Option<String>,
                    Option<String>,
                    Option<String>,
                    String,
                ),
            >(
                "SELECT id, package_id, candidate_number, workstation_id, category, description,
                        evidence_uri, recorded_by, status, resolution_notes, resolved_by,
                        resolved_at, created_at
                 FROM exam_incidents
                 WHERE package_id = ?1 AND status = ?2
                 ORDER BY created_at DESC",
            )
            .bind(pkg)
            .bind(st)
            .fetch_all(pool)
            .await?
        } else {
            sqlx::query_as(
                "SELECT id, package_id, candidate_number, workstation_id, category, description,
                        evidence_uri, recorded_by, status, resolution_notes, resolved_by,
                        resolved_at, created_at
                 FROM exam_incidents
                 WHERE package_id = ?1
                 ORDER BY created_at DESC",
            )
            .bind(pkg)
            .fetch_all(pool)
            .await?
        }
    } else if let Some(st) = status.filter(|s| !s.is_empty()) {
        sqlx::query_as(
            "SELECT id, package_id, candidate_number, workstation_id, category, description,
                    evidence_uri, recorded_by, status, resolution_notes, resolved_by,
                    resolved_at, created_at
             FROM exam_incidents
             WHERE status = ?1
             ORDER BY created_at DESC
             LIMIT 200",
        )
        .bind(st)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT id, package_id, candidate_number, workstation_id, category, description,
                    evidence_uri, recorded_by, status, resolution_notes, resolved_by,
                    resolved_at, created_at
             FROM exam_incidents
             ORDER BY created_at DESC
             LIMIT 200",
        )
        .fetch_all(pool)
        .await?
    };

    Ok(rows
        .into_iter()
        .map(
            |(
                id,
                package_id,
                candidate_number,
                workstation_id,
                category,
                description,
                evidence_uri,
                recorded_by,
                status,
                resolution_notes,
                resolved_by,
                resolved_at,
                created_at,
            )| {
                map_incident_row(
                    id,
                    package_id,
                    candidate_number,
                    workstation_id,
                    category,
                    description,
                    evidence_uri,
                    recorded_by,
                    status,
                    resolution_notes,
                    resolved_by,
                    resolved_at,
                    created_at,
                )
            },
        )
        .collect())
}

pub async fn get_incident(pool: &SqlitePool, id: Uuid) -> Result<Option<IncidentRecord>> {
    let row = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            Option<String>,
            Option<Uuid>,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            String,
        ),
    >(
        "SELECT id, package_id, candidate_number, workstation_id, category, description,
                evidence_uri, recorded_by, status, resolution_notes, resolved_by,
                resolved_at, created_at
         FROM exam_incidents WHERE id = ?1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(
        |(
            id,
            package_id,
            candidate_number,
            workstation_id,
            category,
            description,
            evidence_uri,
            recorded_by,
            status,
            resolution_notes,
            resolved_by,
            resolved_at,
            created_at,
        )| {
            map_incident_row(
                id,
                package_id,
                candidate_number,
                workstation_id,
                category,
                description,
                evidence_uri,
                recorded_by,
                status,
                resolution_notes,
                resolved_by,
                resolved_at,
                created_at,
            )
        },
    ))
}

pub async fn create_incident(
    pool: &SqlitePool,
    package_id: &str,
    category: &str,
    description: Option<&str>,
    candidate_number: Option<&str>,
    workstation_id: Option<Uuid>,
    evidence_uri: Option<&str>,
    recorded_by: Option<&str>,
) -> Result<IncidentRecord> {
    let package_id = package_id.trim();
    if package_id.is_empty() {
        bail!("package_id required");
    }
    if !incident_category_ok(category) {
        bail!("invalid incident category `{category}`");
    }
    let id = Uuid::new_v4();
    let candidate = candidate_number
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let description = description
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let evidence_uri = evidence_uri
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let recorded_by = recorded_by
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    sqlx::query(
        r#"
        INSERT INTO exam_incidents (
            id, package_id, candidate_number, workstation_id, category,
            description, evidence_uri, recorded_by, status
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'open')
        "#,
    )
    .bind(id)
    .bind(package_id)
    .bind(&candidate)
    .bind(workstation_id)
    .bind(category)
    .bind(&description)
    .bind(&evidence_uri)
    .bind(&recorded_by)
    .execute(pool)
    .await?;

    get_incident(pool, id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("incident missing after insert"))
}

pub async fn resolve_incident(
    pool: &SqlitePool,
    id: Uuid,
    resolution_notes: Option<&str>,
    resolved_by: Option<&str>,
) -> Result<IncidentRecord> {
    let existing = get_incident(pool, id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("incident_not_found"))?;
    if existing.status == "resolved" {
        return Ok(existing);
    }
    let notes = resolution_notes
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let by = resolved_by
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    sqlx::query(
        r#"
        UPDATE exam_incidents
        SET status = 'resolved',
            resolution_notes = COALESCE(?2, resolution_notes),
            resolved_by = COALESCE(?3, resolved_by),
            resolved_at = datetime('now')
        WHERE id = ?1
        "#,
    )
    .bind(id)
    .bind(&notes)
    .bind(&by)
    .execute(pool)
    .await?;

    get_incident(pool, id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("incident missing after resolve"))
}

pub async fn register_hardware(
    pool: &SqlitePool,
    kind: &str,
    manufacturer: Option<String>,
    model: Option<String>,
    driver_version: Option<String>,
    workstation_id: Option<Uuid>,
) -> Result<HardwareDevice> {
    let allowed = ["webcam", "fingerprint", "smart_card", "qr_scanner"];
    if !allowed.contains(&kind) {
        bail!("invalid hardware kind `{kind}`");
    }
    let id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO hardware_devices (id, workstation_id, kind, manufacturer, model, driver_version, status)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'unknown')
        "#,
    )
    .bind(id)
    .bind(workstation_id)
    .bind(kind)
    .bind(&manufacturer)
    .bind(&model)
    .bind(&driver_version)
    .execute(pool)
    .await?;
    list_hardware(pool)
        .await?
        .into_iter()
        .find(|h| h.id == id)
        .ok_or_else(|| anyhow::anyhow!("hardware missing after insert"))
}

pub async fn list_hardware(pool: &SqlitePool) -> Result<Vec<HardwareDevice>> {
    let rows = sqlx::query_as::<
        _,
        (
            Uuid,
            Option<Uuid>,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            String,
            Option<String>,
        ),
    >(
        "SELECT id, workstation_id, kind, manufacturer, model, driver_version, status, last_checked_at
         FROM hardware_devices ORDER BY kind, created_at DESC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(
                id,
                workstation_id,
                kind,
                manufacturer,
                model,
                driver_version,
                status,
                last_checked_at,
            )| HardwareDevice {
                id,
                workstation_id,
                kind,
                manufacturer,
                model,
                driver_version,
                status,
                last_checked_at,
            },
        )
        .collect())
}

pub async fn diagnose_hardware(
    pool: &SqlitePool,
    id: Uuid,
    status: &str,
) -> Result<HardwareDevice> {
    sqlx::query(
        "UPDATE hardware_devices SET status = ?2, last_checked_at = datetime('now'), updated_at = datetime('now') WHERE id = ?1",
    )
    .bind(id)
    .bind(status)
    .execute(pool)
    .await?;
    list_hardware(pool)
        .await?
        .into_iter()
        .find(|h| h.id == id)
        .ok_or_else(|| anyhow::anyhow!("hardware not found"))
}

pub fn join_token_ok(provided: &str, expected: &str) -> bool {
    // Empty provided token = open join for Candidate Client on the exam LAN.
    // If a token is supplied, it must match the centre secret.
    if provided.trim().is_empty() {
        return true;
    }
    !expected.is_empty() && provided == expected
}

fn normalize_password(raw: &str) -> String {
    raw.trim()
        .to_lowercase()
        .split_whitespace()
        .collect::<String>()
}

/// Hall password for V1: candidate first name (from roster meta, else first word of full name).
pub fn expected_candidate_password(meta: &Value, candidate_name: &str) -> String {
    let from_meta = meta
        .get("first_name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let expected = from_meta.unwrap_or_else(|| {
        candidate_name
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_string()
    });
    normalize_password(&expected)
}

pub fn candidate_password_matches(meta: &Value, candidate_name: &str, password: &str) -> bool {
    let expected = expected_candidate_password(meta, candidate_name);
    !expected.is_empty() && expected == normalize_password(password)
}

/// Load roster meta JSON for password checks.
pub async fn load_roster_meta(
    pool: &SqlitePool,
    package_id: &str,
    candidate_number: &str,
) -> Result<Value> {
    let row: Option<(sqlx::types::Json<Value>,)> = sqlx::query_as(
        "SELECT meta FROM local_exam_candidates
         WHERE package_id = ?1 AND candidate_number = ?2",
    )
    .bind(package_id)
    .bind(candidate_number.trim())
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|(j,)| j.0).unwrap_or_else(|| json!({})))
}

/// Active exams where this candidate appears on the local roster as registered.
pub async fn eligible_exams_for_candidate(
    pool: &SqlitePool,
    candidate_number: &str,
) -> Result<Vec<(LocalExam, ExamCandidate)>> {
    let number = candidate_number.trim();
    if number.is_empty() {
        bail!("candidate_number required");
    }
    let active = list_active_exams(pool).await?;
    let mut out = Vec::new();
    for exam in active {
        let candidates = list_exam_candidates(pool, &exam.package_id).await?;
        if let Some(c) = candidates.into_iter().find(|c| {
            c.candidate_number.eq_ignore_ascii_case(number)
                && c.registration_status.eq_ignore_ascii_case("registered")
        }) {
            out.push((exam, c));
        }
    }
    Ok(out)
}

pub async fn find_roster_candidate(
    pool: &SqlitePool,
    package_id: &str,
    candidate_number: &str,
) -> Result<Option<ExamCandidate>> {
    let candidates = list_exam_candidates(pool, package_id).await?;
    Ok(candidates.into_iter().find(|c| {
        c.candidate_number
            .eq_ignore_ascii_case(candidate_number.trim())
    }))
}

fn strip_answer_keys(mut value: Value) -> Value {
    fn walk(v: &mut Value) {
        match v {
            Value::Object(map) => {
                map.remove("is_correct");
                map.remove("answer");
                map.remove("explanation");
                map.remove("correct_options");
                map.remove("marking_scheme");
                for child in map.values_mut() {
                    walk(child);
                }
            }
            Value::Array(items) => {
                for item in items {
                    walk(item);
                }
            }
            _ => {}
        }
    }
    walk(&mut value);
    if let Some(obj) = value.as_object_mut() {
        obj.insert("candidate_safe".into(), json!(true));
    }
    value
}

fn load_package_bundle(pool_path: &str, package_id: &str) -> Result<Value> {
    let path = resolve_package_file(pool_path, package_id)
        .ok_or_else(|| anyhow::anyhow!("Package file not found for {package_id}"))?;
    centre_sync::read_package_json(&path)
}

fn pool_seed_u64(parts: &[&str]) -> u64 {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    for part in parts {
        hasher.update(part.as_bytes());
        hasher.update([0u8]);
    }
    let digest = hasher.finalize();
    u64::from_le_bytes(digest[0..8].try_into().unwrap_or([0; 8]))
}

fn shuffle_with_seed<T>(items: &mut [T], mut seed: u64) {
    if items.len() < 2 {
        return;
    }
    for i in (1..items.len()).rev() {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let j = ((seed >> 33) as usize) % (i + 1);
        items.swap(i, j);
    }
}

fn collect_item_question_ids(items: &[Value], out: &mut std::collections::HashSet<String>) {
    for item in items {
        if let Some(qid) = item
            .get("question_id")
            .and_then(|v| v.as_str())
            .map(str::to_string)
            .or_else(|| {
                item.get("question")
                    .and_then(|q| q.get("id"))
                    .and_then(|v| v.as_str())
                    .map(str::to_string)
            })
        {
            out.insert(qid);
        }
    }
}

fn max_sort_order(items: &[Value]) -> i64 {
    items
        .iter()
        .filter_map(|i| i.get("sort_order").and_then(|v| v.as_i64()))
        .max()
        .unwrap_or(-1)
}

fn materialize_pool_into_items(
    pool: &Value,
    section_id: Option<&str>,
    package_id: &str,
    candidate_number: &str,
    used_question_ids: &mut std::collections::HashSet<String>,
    next_sort: &mut i64,
    warnings: &mut Vec<String>,
) -> Vec<Value> {
    let pool_id = pool.get("id").and_then(|v| v.as_str()).unwrap_or("pool");
    let pick_count = pool.get("pick_count").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
    if pick_count == 0 {
        return Vec::new();
    }

    let Some(sources) = pool.get("source_questions").and_then(|v| v.as_array()) else {
        warnings.push(format!(
            "Pool '{pool_id}' has no embedded source questions. Republish and re-pull this examination package."
        ));
        return Vec::new();
    };

    let marks_each = pool.get("marks_each").cloned().unwrap_or(json!(1));
    let pool_title = pool
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let mut candidates: Vec<&Value> = sources
        .iter()
        .filter(|q| {
            q.get("id")
                .and_then(|v| v.as_str())
                .map(|id| !used_question_ids.contains(id))
                .unwrap_or(false)
        })
        .collect();

    if candidates.is_empty() {
        warnings.push(format!(
            "Pool '{pool_id}' has no unused source questions available for picking."
        ));
        return Vec::new();
    }

    let seed = pool_seed_u64(&[package_id, candidate_number, pool_id]);
    shuffle_with_seed(&mut candidates, seed);

    let take = pick_count.min(candidates.len());
    if take < pick_count {
        warnings.push(format!(
            "Pool '{pool_id}' requested {pick_count} picks but only {take} questions were available."
        ));
    }

    let mut out = Vec::with_capacity(take);
    for question in candidates.into_iter().take(take) {
        let qid = question
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");
        used_question_ids.insert(qid.to_string());
        *next_sort += 1;
        out.push(json!({
            "id": format!("pool:{pool_id}:{qid}"),
            "section_id": section_id,
            "question_id": qid,
            "sort_order": *next_sort,
            "marks": marks_each,
            "from_pool_id": pool_id,
            "from_pool_title": pool_title,
            "question": question,
        }));
    }
    out
}

/// Expand section/root pools into concrete items using a deterministic per-candidate pick.
fn materialize_paper_pools(
    paper: &mut Value,
    package_id: &str,
    candidate_number: &str,
) -> Vec<String> {
    let mut warnings = Vec::new();
    let mut used = std::collections::HashSet::new();

    if let Some(items) = paper.get("items").and_then(|v| v.as_array()) {
        collect_item_question_ids(items, &mut used);
    }
    if let Some(sections) = paper.get("sections").and_then(|v| v.as_array()) {
        for section in sections {
            if let Some(items) = section.get("items").and_then(|v| v.as_array()) {
                collect_item_question_ids(items, &mut used);
            }
        }
    }

    if let Some(pools) = paper.get("pools").cloned().and_then(|v| {
        if v.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
            Some(v)
        } else {
            None
        }
    }) {
        let mut next_sort = max_sort_order(
            paper
                .get("items")
                .and_then(|v| v.as_array())
                .map(|a| a.as_slice())
                .unwrap_or(&[]),
        );
        let mut picked = Vec::new();
        if let Some(arr) = pools.as_array() {
            for pool in arr {
                picked.extend(materialize_pool_into_items(
                    pool,
                    None,
                    package_id,
                    candidate_number,
                    &mut used,
                    &mut next_sort,
                    &mut warnings,
                ));
            }
        }
        if let Some(items) = paper.get_mut("items").and_then(|v| v.as_array_mut()) {
            items.extend(picked);
        } else if let Some(obj) = paper.as_object_mut() {
            obj.insert("items".into(), json!(picked));
        }
        if let Some(obj) = paper.as_object_mut() {
            if let Some(pools_mut) = obj.get_mut("pools").and_then(|v| v.as_array_mut()) {
                for pool in pools_mut {
                    if let Some(p) = pool.as_object_mut() {
                        p.remove("source_questions");
                        p.insert("materialized".into(), json!(true));
                    }
                }
            }
        }
    }

    if let Some(sections) = paper.get_mut("sections").and_then(|v| v.as_array_mut()) {
        for section in sections.iter_mut() {
            let section_id = section
                .get("id")
                .and_then(|v| v.as_str())
                .map(str::to_string);
            let pools = section.get("pools").cloned().unwrap_or(json!([]));
            let Some(pool_arr) = pools.as_array() else {
                continue;
            };
            if pool_arr.is_empty() {
                continue;
            }

            let mut next_sort = max_sort_order(
                section
                    .get("items")
                    .and_then(|v| v.as_array())
                    .map(|a| a.as_slice())
                    .unwrap_or(&[]),
            );
            let mut picked = Vec::new();
            for pool in pool_arr {
                picked.extend(materialize_pool_into_items(
                    pool,
                    section_id.as_deref(),
                    package_id,
                    candidate_number,
                    &mut used,
                    &mut next_sort,
                    &mut warnings,
                ));
            }
            if let Some(items) = section.get_mut("items").and_then(|v| v.as_array_mut()) {
                items.extend(picked);
            } else if let Some(obj) = section.as_object_mut() {
                obj.insert("items".into(), json!(picked));
            }
            if let Some(pools_mut) = section.get_mut("pools").and_then(|v| v.as_array_mut()) {
                for pool in pools_mut {
                    if let Some(p) = pool.as_object_mut() {
                        p.remove("source_questions");
                        p.insert("materialized".into(), json!(true));
                    }
                }
            }
        }
    }

    if let Some(obj) = paper.as_object_mut() {
        obj.insert("pools_materialized".into(), json!(true));
        if !warnings.is_empty() {
            obj.insert("pool_warnings".into(), json!(warnings));
        }
    }
    warnings
}

/// Candidate-safe paper + instructions from the verified sync package on disk.
/// Pool sections are materialised into concrete items for this candidate.
pub async fn load_candidate_paper(
    pool: &SqlitePool,
    package_id: &str,
    candidate_number: &str,
) -> Result<Value> {
    let exam = list_exams(pool)
        .await?
        .into_iter()
        .find(|e| e.package_id == package_id)
        .ok_or_else(|| anyhow::anyhow!("Examination not found."))?;
    if !(exam.readiness == "ready" || exam.readiness == "in_progress") {
        bail!("Examination is not open for candidates.");
    }
    let path: (String,) = sqlx::query_as("SELECT path FROM sync_packages WHERE package_id = ?1")
        .bind(package_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Package not synced locally."))?;
    let bundle = load_package_bundle(&path.0, package_id)?;
    let payload = bundle
        .get("payload")
        .cloned()
        .unwrap_or_else(|| bundle.clone());
    let mut safe = strip_answer_keys(payload);
    let _warnings = materialize_paper_pools(&mut safe, package_id, candidate_number.trim());
    Ok(json!({
        "exam": exam,
        "manifest": bundle.get("manifest").cloned().unwrap_or(json!({})),
        "paper": safe,
    }))
}

pub async fn persist_candidate_answers(
    pool: &SqlitePool,
    package_id: &str,
    candidate_number: &str,
    event_kind: &str,
    client_event_id: Option<&str>,
    payload: Value,
) -> Result<Uuid> {
    if !roster_candidate_exists(pool, package_id, candidate_number).await? {
        bail!("Candidate is not on this exam roster.");
    }
    let id = Uuid::new_v4();
    let client_id = client_event_id
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    if let Some(ref cid) = client_id {
        let existing: Option<(Uuid,)> = sqlx::query_as(
            "SELECT id FROM candidate_answer_events
             WHERE package_id = ?1 AND candidate_number = ?2 AND client_event_id = ?3",
        )
        .bind(package_id)
        .bind(candidate_number)
        .bind(cid)
        .fetch_optional(pool)
        .await?;
        if let Some((existing_id,)) = existing {
            return Ok(existing_id);
        }
    }

    sqlx::query(
        r#"
        INSERT INTO candidate_answer_events
            (id, package_id, candidate_number, event_kind, client_event_id, payload)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6)
        "#,
    )
    .bind(id)
    .bind(package_id)
    .bind(candidate_number)
    .bind(event_kind)
    .bind(&client_id)
    .bind(sqlx::types::Json(payload))
    .execute(pool)
    .await
    .context("persist candidate answers")?;
    Ok(id)
}

pub async fn latest_candidate_answers(
    pool: &SqlitePool,
    package_id: &str,
    candidate_number: &str,
) -> Result<Option<Value>> {
    let row: Option<(sqlx::types::Json<Value>,)> = sqlx::query_as(
        "SELECT payload FROM candidate_answer_events
         WHERE package_id = ?1 AND candidate_number = ?2 AND event_kind = 'answers'
         ORDER BY created_at DESC LIMIT 1",
    )
    .bind(package_id)
    .bind(candidate_number)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|(j,)| j.0))
}

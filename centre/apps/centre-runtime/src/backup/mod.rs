//! Centre operational backups — never include examination package files (questions).

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Context, Result};
use base64::Engine;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{Column, Row, SqlitePool};
use uuid::Uuid;

use crate::ops::store::candidates_writing_count;

pub const FORMAT_VERSION: u32 = 1;
pub const FORMAT_KIND: &str = "cbt-centre-ops-backup";

/// Tables exported (ops / sync metadata). Package JSON files are never copied.
pub const TABLE_ALLOWLIST: &[&str] = &[
    "sync_checkpoints",
    "sync_packages", // metadata + path pointer only — not the paper file
    "sync_inbound_events",
    "sync_outbound_events",
    "sync_audit",
    "local_examinations",
    "local_exam_candidates",
    "candidate_sessions",
    "candidate_answer_events",
    "attendance_records",
    "exam_incidents",
    "workstations",
    "hardware_devices",
    "centre_settings",
    "centre_profile",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupManifest {
    pub format: String,
    pub format_version: u32,
    pub id: String,
    pub created_at: String,
    pub runtime_version: String,
    pub excludes_exam_packages: bool,
    pub excludes_package_files: bool,
    pub tables: Vec<String>,
    pub files: Vec<String>,
    pub notes: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupListItem {
    pub id: String,
    pub created_at: String,
    pub path: String,
    pub bytes: u64,
    pub excludes_exam_packages: bool,
    pub tables: usize,
    pub notes: String,
}

fn backups_root(centre_data_dir: &str) -> PathBuf {
    PathBuf::from(centre_data_dir).join("backups")
}

fn validate_backup_id(id: &str) -> Result<()> {
    // IDs look like 20261213T120000Z-abcd1234
    if id.is_empty()
        || id.len() > 80
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(anyhow!("Invalid backup id."));
    }
    Ok(())
}

fn backup_dir(centre_data_dir: &str, id: &str) -> PathBuf {
    backups_root(centre_data_dir).join(id)
}

fn dir_size(path: &Path) -> u64 {
    let mut total = 0u64;
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            total = total.saturating_add(dir_size(&p));
        } else if let Ok(meta) = entry.metadata() {
            total = total.saturating_add(meta.len());
        }
    }
    total
}

async fn dump_table(pool: &SqlitePool, table: &str) -> Result<Value> {
    if !TABLE_ALLOWLIST.contains(&table) {
        return Err(anyhow!("Table `{table}` is not allowed in backup."));
    }
    let sql = if table == "sync_inbound_events" {
        format!(
            "SELECT * FROM {table} WHERE entity_type <> 'examination_package' ORDER BY event_id"
        )
    } else if table == "sync_audit" {
        format!("SELECT * FROM {table} ORDER BY id")
    } else {
        format!("SELECT * FROM {table}")
    };
    let rows = sqlx::query(&sql)
        .fetch_all(pool)
        .await
        .with_context(|| format!("dump {table}"))?;
    let mut out = Vec::with_capacity(rows.len());
    for row in &rows {
        out.push(sqlite_row_to_json(row));
    }
    Ok(Value::Array(out))
}

fn sqlite_row_to_json(row: &sqlx::sqlite::SqliteRow) -> Value {
    let mut map = serde_json::Map::new();
    for (i, col) in row.columns().iter().enumerate() {
        map.insert(col.name().to_string(), row_value(row, i));
    }
    Value::Object(map)
}

fn row_value(row: &sqlx::sqlite::SqliteRow, index: usize) -> Value {
    // `try_get::<i64>` turns SQL NULL into 0, which then violates foreign keys on restore.
    // Option decode is None only for NULL. Uuid values are blobs inside TEXT columns, so
    // they are accepted only after text and number decodes refuse them.
    if let Ok(Some(value)) = row.try_get::<Option<i64>, _>(index) {
        return json!(value);
    }
    if let Ok(Some(value)) = row.try_get::<Option<f64>, _>(index) {
        return json!(value);
    }
    if let Ok(Some(text)) = row.try_get::<Option<String>, _>(index) {
        let trimmed = text.trim_start();
        if trimmed.starts_with('{') || trimmed.starts_with('[') {
            return serde_json::from_str(&text).unwrap_or(Value::String(text));
        }
        return Value::String(text);
    }
    if let Ok(Some(bytes)) = row.try_get::<Option<Vec<u8>>, _>(index) {
        if let Ok(id) = Uuid::from_slice(&bytes) {
            return json!({ "$uuid": id.to_string() });
        }
        return json!({
            "$blob": base64::engine::general_purpose::STANDARD.encode(bytes)
        });
    }
    Value::Null
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<Vec<String>> {
    let mut copied = Vec::new();
    if !src.exists() {
        return Ok(copied);
    }
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copied.extend(copy_dir_recursive(&from, &to)?);
        } else {
            fs::copy(&from, &to)?;
            copied.push(to.to_string_lossy().to_string());
        }
    }
    Ok(copied)
}

pub async fn create_backup(
    pool: &SqlitePool,
    centre_data_dir: &str,
    runtime_version: &str,
    notes: Option<String>,
) -> Result<BackupManifest> {
    let writing = candidates_writing_count(pool).await?;
    if writing > 0 {
        return Err(anyhow!(
            "Cannot create a backup while {writing} candidate(s) are still writing."
        ));
    }

    let id = format!(
        "{}-{}",
        Utc::now().format("%Y%m%dT%H%M%SZ"),
        &Uuid::new_v4().to_string()[..8]
    );
    let root = backup_dir(centre_data_dir, &id);
    let tables_dir = root.join("tables");
    let files_dir = root.join("files");
    fs::create_dir_all(&tables_dir)?;
    fs::create_dir_all(files_dir.join("attendance"))?;

    let mut tables = Vec::new();
    for table in TABLE_ALLOWLIST {
        let data = dump_table(pool, table).await?;
        let path = tables_dir.join(format!("{table}.json"));
        fs::write(&path, serde_json::to_vec_pretty(&data)?)?;
        tables.push((*table).to_string());
    }

    let attendance_src = PathBuf::from(centre_data_dir).join("attendance");
    let attendance_dst = files_dir.join("attendance");
    let _ = copy_dir_recursive(&attendance_src, &attendance_dst)?;

    let network_src = PathBuf::from(centre_data_dir).join("network_plan.json");
    if network_src.is_file() {
        fs::copy(&network_src, files_dir.join("network_plan.json"))?;
    }

    // Explicitly do NOT copy sync/packages/*.json (exam papers / question banks).
    let files = walk_rel(&files_dir)?;

    let notes = notes.unwrap_or_else(|| {
        "Operational backup only. Examination question packages are excluded — re-download from Cloud after restore.".into()
    });

    let mut manifest = BackupManifest {
        format: FORMAT_KIND.into(),
        format_version: FORMAT_VERSION,
        id: id.clone(),
        created_at: Utc::now().to_rfc3339(),
        runtime_version: runtime_version.into(),
        excludes_exam_packages: true,
        excludes_package_files: true,
        tables,
        files,
        notes,
        bytes: 0,
    };
    fs::write(
        root.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    manifest.bytes = dir_size(&root);
    fs::write(
        root.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;

    Ok(manifest)
}

fn walk_rel(files_dir: &Path) -> Result<Vec<String>> {
    let mut out = Vec::new();
    if !files_dir.exists() {
        return Ok(out);
    }
    fn walk(cur: &Path, base: &Path, out: &mut Vec<String>) -> Result<()> {
        for entry in fs::read_dir(cur)? {
            let entry = entry?;
            let p = entry.path();
            if p.is_dir() {
                walk(&p, base, out)?;
            } else if let Ok(rel) = p.strip_prefix(base) {
                out.push(format!(
                    "files/{}",
                    rel.to_string_lossy().replace('\\', "/")
                ));
            }
        }
        Ok(())
    }
    walk(files_dir, files_dir, &mut out)?;
    out.sort();
    Ok(out)
}

pub fn list_backups(centre_data_dir: &str) -> Result<Vec<BackupListItem>> {
    let root = backups_root(centre_data_dir);
    if !root.exists() {
        return Ok(vec![]);
    }
    let mut items = Vec::new();
    for entry in fs::read_dir(&root)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let manifest_path = path.join("manifest.json");
        if !manifest_path.is_file() {
            continue;
        }
        let raw = fs::read_to_string(&manifest_path)?;
        let Ok(manifest) = serde_json::from_str::<BackupManifest>(&raw) else {
            continue;
        };
        items.push(BackupListItem {
            id: manifest.id.clone(),
            created_at: manifest.created_at,
            path: path.to_string_lossy().to_string(),
            bytes: if manifest.bytes > 0 {
                manifest.bytes
            } else {
                dir_size(&path)
            },
            excludes_exam_packages: manifest.excludes_exam_packages,
            tables: manifest.tables.len(),
            notes: manifest.notes,
        });
    }
    items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Ok(items)
}

pub fn delete_backup(centre_data_dir: &str, id: &str) -> Result<()> {
    validate_backup_id(id)?;
    let path = backup_dir(centre_data_dir, id);
    if !path.exists() {
        return Err(anyhow!("Backup `{id}` not found."));
    }
    // Safety: only delete under backups/
    let root = backups_root(centre_data_dir)
        .canonicalize()
        .unwrap_or_else(|_| backups_root(centre_data_dir));
    let canon = path.canonicalize().unwrap_or(path.clone());
    if !canon.starts_with(&root) {
        return Err(anyhow!(
            "Refusing to delete path outside backups directory."
        ));
    }
    fs::remove_dir_all(&canon)?;
    Ok(())
}

pub fn read_manifest(centre_data_dir: &str, id: &str) -> Result<BackupManifest> {
    validate_backup_id(id)?;
    let path = backup_dir(centre_data_dir, id).join("manifest.json");
    let raw = fs::read_to_string(&path).with_context(|| format!("backup `{id}` missing"))?;
    Ok(serde_json::from_str(&raw)?)
}

async fn restore_table(pool: &SqlitePool, table: &str, rows: &Value) -> Result<u64> {
    let arr = rows.as_array().cloned().unwrap_or_default();
    if arr.is_empty() {
        return Ok(0);
    }
    if !TABLE_ALLOWLIST.contains(&table) {
        return Err(anyhow!("Table `{table}` is not allowed in restore."));
    }
    let mut inserted = 0u64;
    for row in arr {
        let Some(obj) = row.as_object() else {
            continue;
        };
        let cols: Vec<&str> = obj
            .keys()
            .map(String::as_str)
            .filter(|name| name.chars().all(|c| c.is_ascii_lowercase() || c == '_'))
            .collect();
        if cols.is_empty() {
            continue;
        }
        let placeholders: Vec<String> = (1..=cols.len()).map(|i| format!("?{i}")).collect();
        let sql = format!(
            "INSERT INTO {table} ({}) VALUES ({})",
            cols.join(", "),
            placeholders.join(", ")
        );
        let mut query = sqlx::query(&sql);
        for col in &cols {
            query = bind_json_value(query, &obj[*col]);
        }
        query
            .execute(pool)
            .await
            .with_context(|| format!("insert into {table}"))?;
        inserted += 1;
    }
    Ok(inserted)
}

fn bind_json_value<'q>(
    query: sqlx::query::Query<'q, sqlx::Sqlite, sqlx::sqlite::SqliteArguments<'q>>,
    value: &'q Value,
) -> sqlx::query::Query<'q, sqlx::Sqlite, sqlx::sqlite::SqliteArguments<'q>> {
    match value {
        Value::Null => query.bind(None::<String>),
        Value::Bool(v) => query.bind(if *v { "true" } else { "false" }),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                query.bind(i)
            } else {
                query.bind(n.as_f64())
            }
        }
        Value::String(s) => query.bind(s.as_str()),
        Value::Object(map) if map.len() == 1 && map.contains_key("$uuid") => {
            match map
                .get("$uuid")
                .and_then(|v| v.as_str())
                .and_then(|text| Uuid::parse_str(text).ok())
            {
                Some(id) => query.bind(id),
                None => query.bind(Value::Object(map.clone()).to_string()),
            }
        }
        Value::Object(map) if map.len() == 1 && map.contains_key("$blob") => {
            match map
                .get("$blob")
                .and_then(|v| v.as_str())
                .and_then(|text| base64::engine::general_purpose::STANDARD.decode(text).ok())
            {
                Some(bytes) => query.bind(bytes),
                None => query.bind(Value::Object(map.clone()).to_string()),
            }
        }
        other => query.bind(other.to_string()),
    }
}

pub async fn restore_backup(pool: &SqlitePool, centre_data_dir: &str, id: &str) -> Result<Value> {
    validate_backup_id(id)?;
    let writing = candidates_writing_count(pool).await?;
    if writing > 0 {
        return Err(anyhow!(
            "Cannot restore while {writing} candidate(s) are still writing."
        ));
    }

    let root = backup_dir(centre_data_dir, id);
    let manifest = read_manifest(centre_data_dir, id)?;
    if manifest.format != FORMAT_KIND {
        return Err(anyhow!("Unsupported backup format."));
    }
    if !manifest.excludes_exam_packages {
        return Err(anyhow!(
            "Refusing to restore a backup that claims to include exam packages."
        ));
    }

    // Wipe ops tables (keep ability to re-insert sync_packages stubs). Package files on disk
    // are left alone; missing papers must be re-pulled from Cloud.
    // Children first. SQLite has no TRUNCATE; foreign keys are enforced on the pool.
    for table in [
        "candidate_answer_events",
        "candidate_sessions",
        "attendance_records",
        "exam_incidents",
        "local_exam_candidates",
        "hardware_devices",
        "workstations",
        "local_examinations",
        "sync_outbound_events",
        "sync_inbound_events",
        "sync_audit",
        "sync_checkpoints",
        "centre_settings",
        "centre_profile",
        "sync_packages",
    ] {
        if !TABLE_ALLOWLIST.contains(&table) {
            continue;
        }
        sqlx::query(&format!("DELETE FROM {table}"))
            .execute(pool)
            .await
            .with_context(|| format!("clear {table} before restore"))?;
    }

    let mut restored_tables = serde_json::Map::new();
    // Restore order respects FKs: sync_packages before local_examinations, etc.
    let order = [
        "sync_checkpoints",
        "sync_packages",
        "sync_inbound_events",
        "sync_outbound_events",
        "sync_audit",
        "local_examinations",
        "local_exam_candidates",
        "candidate_sessions",
        "candidate_answer_events",
        "attendance_records",
        "exam_incidents",
        "workstations",
        "hardware_devices",
        "centre_settings",
        "centre_profile",
    ];
    for table in order {
        let path = root.join("tables").join(format!("{table}.json"));
        if !path.is_file() {
            continue;
        }
        let raw = fs::read_to_string(&path)?;
        let rows: Value = serde_json::from_str(&raw)?;
        // After restore, mark packages as needing pull if file missing.
        let n = if table == "sync_packages" {
            restore_packages_metadata(pool, &rows, centre_data_dir).await?
        } else {
            restore_table(pool, table, &rows).await?
        };
        restored_tables.insert(table.into(), json!(n));
    }

    // Restore attendance photos + network plan (never sync/packages).
    let files_src = root.join("files").join("attendance");
    let files_dst = PathBuf::from(centre_data_dir).join("attendance");
    let _ = copy_dir_recursive(&files_src, &files_dst)?;
    let network_src = root.join("files").join("network_plan.json");
    if network_src.is_file() {
        let dst = PathBuf::from(centre_data_dir).join("network_plan.json");
        fs::copy(&network_src, &dst)?;
    }

    Ok(json!({
        "id": id,
        "restored_tables": restored_tables,
        "excludes_exam_packages": true,
        "next_step": "Download examinations from Cloud again — question papers were intentionally not restored.",
    }))
}

async fn restore_packages_metadata(
    pool: &SqlitePool,
    rows: &Value,
    centre_data_dir: &str,
) -> Result<u64> {
    let arr = rows.as_array().cloned().unwrap_or_default();
    let mut n = 0u64;
    for row in arr {
        let obj = match row.as_object() {
            Some(o) => o,
            None => continue,
        };
        let package_id = obj
            .get("package_id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if package_id.is_empty() {
            continue;
        }
        let version = obj
            .get("version")
            .and_then(|v| v.as_str())
            .unwrap_or("1.0.0")
            .to_string();
        let sha = obj
            .get("content_sha256")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let path = PathBuf::from(centre_data_dir)
            .join("sync")
            .join("packages")
            .join(format!("{package_id}.json"));
        let status = if path.is_file() {
            "verified"
        } else {
            "needs_pull"
        };
        sqlx::query(
            r#"
            INSERT INTO sync_packages (package_id, version, content_sha256, path, status)
            VALUES (?1, ?2, ?3, ?4, ?5)
            ON CONFLICT (package_id) DO UPDATE
              SET version = EXCLUDED.version,
                  content_sha256 = EXCLUDED.content_sha256,
                  path = EXCLUDED.path,
                  status = EXCLUDED.status
            "#,
        )
        .bind(&package_id)
        .bind(&version)
        .bind(&sha)
        .bind(path.to_string_lossy().to_string())
        .bind(status)
        .execute(pool)
        .await?;
        n += 1;
    }
    Ok(n)
}

pub fn status_summary(centre_data_dir: &str) -> Value {
    let items = list_backups(centre_data_dir).unwrap_or_default();
    let last = items.first();
    json!({
        "backup_dir": backups_root(centre_data_dir).to_string_lossy(),
        "count": items.len(),
        "last": last,
        "excludes_exam_packages": true,
        "policy": "Operational data only. Examination question packages are never archived.",
    })
}

//! Centre operational backups — never include examination package files (questions).

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Context, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::PgPool;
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

async fn dump_table(pool: &PgPool, table: &str) -> Result<Value> {
    // Filter inbound package envelopes so we never archive paper payloads.
    let sql = if table == "sync_inbound_events" {
        format!(
            "SELECT COALESCE(json_agg(row_to_json(t)), '[]'::json) \
             FROM (SELECT * FROM {table} WHERE entity_type <> 'examination_package' ORDER BY 1) t"
        )
    } else if table == "sync_audit" {
        format!(
            "SELECT COALESCE(json_agg(row_to_json(t)), '[]'::json) \
             FROM (SELECT * FROM {table} ORDER BY id) t"
        )
    } else {
        format!(
            "SELECT COALESCE(json_agg(row_to_json(t)), '[]'::json) \
             FROM (SELECT * FROM {table}) t"
        )
    };
    let row: (Value,) = sqlx::query_as(&sql)
        .fetch_one(pool)
        .await
        .with_context(|| format!("dump {table}"))?;
    Ok(row.0)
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
    pool: &PgPool,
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
    fs::write(root.join("manifest.json"), serde_json::to_vec_pretty(&manifest)?)?;
    manifest.bytes = dir_size(&root);
    fs::write(root.join("manifest.json"), serde_json::to_vec_pretty(&manifest)?)?;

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
    let root = backups_root(centre_data_dir).canonicalize().unwrap_or_else(|_| backups_root(centre_data_dir));
    let canon = path.canonicalize().unwrap_or(path.clone());
    if !canon.starts_with(&root) {
        return Err(anyhow!("Refusing to delete path outside backups directory."));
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

async fn restore_table(pool: &PgPool, table: &str, rows: &Value) -> Result<u64> {
    let arr = rows.as_array().cloned().unwrap_or_default();
    if arr.is_empty() {
        return Ok(0);
    }
    // Allowlisted table names only — never interpolate untrusted identifiers.
    if !TABLE_ALLOWLIST.contains(&table) {
        return Err(anyhow!("Table `{table}` is not allowed in restore."));
    }
    let sql = format!(
        "INSERT INTO {table} SELECT * FROM jsonb_populate_recordset(NULL::{table}, $1::jsonb)"
    );
    let result = sqlx::query(&sql)
        .bind(rows)
        .execute(pool)
        .await
        .with_context(|| format!("insert into {table}"))?;
    Ok(result.rows_affected())
}

pub async fn restore_backup(
    pool: &PgPool,
    centre_data_dir: &str,
    id: &str,
) -> Result<Value> {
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
    sqlx::query(
        r#"
        TRUNCATE TABLE
            candidate_answer_events,
            candidate_sessions,
            attendance_records,
            exam_incidents,
            local_exam_candidates,
            hardware_devices,
            workstations,
            local_examinations,
            sync_outbound_events,
            sync_inbound_events,
            sync_audit,
            sync_checkpoints,
            centre_settings,
            centre_profile,
            sync_packages
        RESTART IDENTITY CASCADE
        "#,
    )
    .execute(pool)
    .await
    .context("truncate before restore")?;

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
    pool: &PgPool,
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
            VALUES ($1, $2, $3, $4, $5)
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

use anyhow::{Context, Result};
use async_trait::async_trait;
use centre_sync::{OutboundRecord, OutboundStatus, SyncStore};
use serde_json::{json, Value};
use sqlx::SqlitePool;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub struct CentreSyncStore {
    pool: SqlitePool,
    dir: PathBuf,
}

impl CentreSyncStore {
    pub fn new(pool: SqlitePool, dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(dir.join("packages"));
        Self { pool, dir }
    }
}

fn parse_status(s: &str) -> OutboundStatus {
    match s {
        "acked" => OutboundStatus::Acked,
        "dead" => OutboundStatus::Dead,
        "in_flight" => OutboundStatus::InFlight,
        _ => OutboundStatus::Pending,
    }
}

fn status_str(s: &OutboundStatus) -> &'static str {
    match s {
        OutboundStatus::Pending => "pending",
        OutboundStatus::InFlight => "in_flight",
        OutboundStatus::Acked => "acked",
        OutboundStatus::Dead => "dead",
    }
}

#[async_trait]
impl SyncStore for CentreSyncStore {
    async fn get_checkpoint(&self, channel: &str) -> Result<Option<String>> {
        let row: Option<(String,)> =
            sqlx::query_as("SELECT cursor_token FROM sync_checkpoints WHERE channel = ?1")
                .bind(channel)
                .fetch_optional(&self.pool)
                .await
                .context("get checkpoint")?;
        Ok(row.map(|r| r.0))
    }

    async fn set_checkpoint(&mut self, channel: &str, cursor: &str) -> Result<()> {
        sqlx::query(
            "INSERT INTO sync_checkpoints (channel, cursor_token, updated_at)
             VALUES (?1, ?2, datetime('now'))
             ON CONFLICT (channel) DO UPDATE
             SET cursor_token = EXCLUDED.cursor_token, updated_at = datetime('now')",
        )
        .bind(channel)
        .bind(cursor)
        .execute(&self.pool)
        .await
        .context("set checkpoint")?;
        Ok(())
    }

    async fn inbound_seen(&self, event_id: &Uuid) -> Result<bool> {
        let row: Option<(Uuid,)> =
            sqlx::query_as("SELECT event_id FROM sync_inbound_events WHERE event_id = ?1")
                .bind(event_id)
                .fetch_optional(&self.pool)
                .await?;
        Ok(row.is_some())
    }

    async fn record_inbound(
        &mut self,
        event_id: &Uuid,
        entity_type: &str,
        payload: &Value,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO sync_inbound_events (event_id, entity_type, payload)
             VALUES (?1, ?2, ?3)
             ON CONFLICT (event_id) DO NOTHING",
        )
        .bind(event_id)
        .bind(entity_type)
        .bind(payload)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn list_outbound_due(&self) -> Result<Vec<OutboundRecord>> {
        let rows = sqlx::query_as::<
            _,
            (
                Uuid,
                String,
                Value,
                String,
                i32,
                Option<String>,
                Option<String>,
                String,
                String,
            ),
        >(
            "SELECT event_id, entity_type, payload, status, attempts,
                    next_retry_at, last_error, created_at, updated_at
             FROM sync_outbound_events
             WHERE status = 'pending'
               AND (next_retry_at IS NULL OR datetime(next_retry_at) <= datetime('now'))
             ORDER BY datetime(created_at) ASC
             LIMIT 100",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(
                |(
                    event_id,
                    entity_type,
                    payload,
                    status,
                    attempts,
                    next_retry_at,
                    last_error,
                    created_at,
                    updated_at,
                )| {
                    OutboundRecord {
                        event_id,
                        entity_type,
                        payload,
                        status: parse_status(&status),
                        attempts: attempts as u32,
                        next_retry_at,
                        last_error,
                        created_at,
                        updated_at,
                    }
                },
            )
            .collect())
    }

    async fn list_outbound_all(&self) -> Result<Vec<OutboundRecord>> {
        let rows = sqlx::query_as::<
            _,
            (
                Uuid,
                String,
                Value,
                String,
                i32,
                Option<String>,
                Option<String>,
                String,
                String,
            ),
        >(
            "SELECT event_id, entity_type, payload, status, attempts,
                    next_retry_at, last_error, created_at, updated_at
             FROM sync_outbound_events
             ORDER BY created_at DESC
             LIMIT 200",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(
                |(
                    event_id,
                    entity_type,
                    payload,
                    status,
                    attempts,
                    next_retry_at,
                    last_error,
                    created_at,
                    updated_at,
                )| {
                    OutboundRecord {
                        event_id,
                        entity_type,
                        payload,
                        status: parse_status(&status),
                        attempts: attempts as u32,
                        next_retry_at,
                        last_error,
                        created_at,
                        updated_at,
                    }
                },
            )
            .collect())
    }

    async fn upsert_outbound(&mut self, record: &OutboundRecord) -> Result<()> {
        sqlx::query(
            "INSERT INTO sync_outbound_events
                (event_id, entity_type, payload, status, attempts, next_retry_at, last_error, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, COALESCE(?8, datetime('now')), datetime('now'))
             ON CONFLICT (event_id) DO UPDATE SET
                entity_type = EXCLUDED.entity_type,
                payload = EXCLUDED.payload,
                status = EXCLUDED.status,
                attempts = EXCLUDED.attempts,
                next_retry_at = EXCLUDED.next_retry_at,
                last_error = EXCLUDED.last_error,
                updated_at = datetime('now')",
        )
        .bind(record.event_id)
        .bind(&record.entity_type)
        .bind(&record.payload)
        .bind(status_str(&record.status))
        .bind(record.attempts as i32)
        .bind(&record.next_retry_at)
        .bind(&record.last_error)
        .bind(&record.created_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_outbound(&self, event_id: &Uuid) -> Result<Option<OutboundRecord>> {
        let row = sqlx::query_as::<
            _,
            (
                Uuid,
                String,
                Value,
                String,
                i32,
                Option<String>,
                Option<String>,
                String,
                String,
            ),
        >(
            "SELECT event_id, entity_type, payload, status, attempts,
                    next_retry_at, last_error, created_at, updated_at
             FROM sync_outbound_events WHERE event_id = ?1",
        )
        .bind(event_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(
            |(
                event_id,
                entity_type,
                payload,
                status,
                attempts,
                next_retry_at,
                last_error,
                created_at,
                updated_at,
            )| {
                OutboundRecord {
                    event_id,
                    entity_type,
                    payload,
                    status: parse_status(&status),
                    attempts: attempts as u32,
                    next_retry_at,
                    last_error,
                    created_at,
                    updated_at,
                }
            },
        ))
    }

    async fn save_package_meta(
        &mut self,
        package_id: &str,
        version: &str,
        sha256: &str,
        path: &str,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO sync_packages (package_id, version, content_sha256, path, status, verified_at)
             VALUES (?1, ?2, ?3, ?4, 'verified', datetime('now'))
             ON CONFLICT (package_id) DO UPDATE SET
                version = EXCLUDED.version,
                content_sha256 = EXCLUDED.content_sha256,
                path = EXCLUDED.path,
                status = 'verified',
                verified_at = datetime('now')",
        )
        .bind(package_id)
        .bind(version)
        .bind(sha256)
        .bind(path)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn list_packages(&self) -> Result<Vec<Value>> {
        let rows = sqlx::query_as::<_, (String, String, String, String, String, String)>(
            "SELECT package_id, version, content_sha256, path, status, verified_at
             FROM sync_packages ORDER BY verified_at DESC",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|(package_id, version, sha, path, status, verified_at)| {
                json!({
                    "package_id": package_id,
                    "version": version,
                    "content_sha256": sha,
                    "path": path,
                    "status": status,
                    "verified_at": verified_at,
                })
            })
            .collect())
    }

    async fn audit(&mut self, action: &str, detail: Value) -> Result<()> {
        sqlx::query("INSERT INTO sync_audit (action, detail) VALUES (?1, ?2)")
            .bind(action)
            .bind(detail)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list_audit(&self, limit: usize) -> Result<Vec<Value>> {
        let rows = sqlx::query_as::<_, (i64, String, Value, String)>(
            "SELECT id, action, detail, created_at FROM sync_audit
             ORDER BY id DESC LIMIT ?1",
        )
        .bind(limit as i64)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|(id, action, detail, created_at)| {
                json!({ "id": id, "action": action, "detail": detail, "created_at": created_at })
            })
            .collect())
    }

    fn sync_dir(&self) -> &Path {
        &self.dir
    }
}

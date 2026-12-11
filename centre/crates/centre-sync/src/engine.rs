use anyhow::{bail, Context, Result};
use async_trait::async_trait;
use cbt_common::package::PackageSignature;
use cbt_common::sync::SyncEnvelope;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use uuid::Uuid;

use crate::client::MasterSyncClient;
use crate::download::{
    finalize_part, package_final_path, package_part_path, resume_offset, write_chunk,
};
use crate::queue::{
    enqueue_outbound, mark_acked, mark_retry, requeue_dead, OutboundRecord, OutboundStatus,
};
use crate::verify::{canonical_json, content_sha256_str, verify_package, SigningKeyInfo};
use crate::SCHEMA_VERSION;

/// Persistence bridge implemented by Runtime (SQLx) or tests (in-memory).
#[async_trait]
pub trait SyncStore: Send + Sync {
    async fn get_checkpoint(&self, channel: &str) -> Result<Option<String>>;
    async fn set_checkpoint(&mut self, channel: &str, cursor: &str) -> Result<()>;
    async fn inbound_seen(&self, event_id: &Uuid) -> Result<bool>;
    async fn record_inbound(
        &mut self,
        event_id: &Uuid,
        entity_type: &str,
        payload: &Value,
    ) -> Result<()>;
    async fn list_outbound_due(&self) -> Result<Vec<OutboundRecord>>;
    async fn list_outbound_all(&self) -> Result<Vec<OutboundRecord>>;
    async fn upsert_outbound(&mut self, record: &OutboundRecord) -> Result<()>;
    async fn get_outbound(&self, event_id: &Uuid) -> Result<Option<OutboundRecord>>;
    async fn save_package_meta(
        &mut self,
        package_id: &str,
        version: &str,
        sha256: &str,
        path: &str,
    ) -> Result<()>;
    async fn list_packages(&self) -> Result<Vec<Value>>;
    async fn audit(&mut self, action: &str, detail: Value) -> Result<()>;
    async fn list_audit(&self, limit: usize) -> Result<Vec<Value>>;
    fn sync_dir(&self) -> &Path;
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PullResult {
    pub ok: bool,
    pub master_reachable: bool,
    pub envelopes_applied: u32,
    pub packages_verified: u32,
    pub duplicates_skipped: u32,
    pub next_cursor: Option<String>,
    pub errors: Vec<String>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PushResult {
    pub ok: bool,
    pub master_reachable: bool,
    pub acked: u32,
    pub retried: u32,
    pub dead: u32,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncEngineStatus {
    pub schema_version: u32,
    pub configured: bool,
    pub master_base_url: Option<String>,
    pub checkpoint_master_to_centre: Option<String>,
    pub outbound_pending: u32,
    pub outbound_dead: u32,
    pub packages: u32,
}

pub fn pull_result_summary(result: &PullResult) -> String {
    format!(
        "applied={} packages={} dupes={} reachable={}",
        result.envelopes_applied,
        result.packages_verified,
        result.duplicates_skipped,
        result.master_reachable
    )
}

pub async fn run_pull(store: &mut dyn SyncStore, client: &MasterSyncClient) -> Result<PullResult> {
    let mut result = PullResult {
        master_reachable: client.probe_reachable().await,
        ..Default::default()
    };
    if !result.master_reachable {
        result.ok = false;
        result
            .errors
            .push("Master unreachable — local data unchanged.".into());
        store.audit("pull_offline", json!({ "ok": false })).await?;
        return Ok(result);
    }

    let key = client.signing_key().await.context("fetch signing key")?;
    let since = store.get_checkpoint("master_to_centre").await?;
    let manifest = client.manifest(since.as_deref()).await?;

    for envelope in &manifest.envelopes {
        match apply_envelope(store, client, &key, envelope, &mut result).await {
            Ok(()) => {}
            Err(e) => result.errors.push(format!("{}: {e}", envelope.event_id)),
        }
    }

    result.ok = result.errors.is_empty();
    // Only advance the cursor when every envelope applied. Otherwise a failed
    // package (e.g. SHA mismatch) would be skipped forever on the next pull.
    if result.ok {
        if let Some(cursor) = &manifest.next_cursor {
            store.set_checkpoint("master_to_centre", cursor).await?;
            result.next_cursor = Some(cursor.clone());
        } else if let Some(last) = manifest.envelopes.last() {
            let cursor = last.updated_at.clone();
            store.set_checkpoint("master_to_centre", &cursor).await?;
            result.next_cursor = Some(cursor);
        }
    }
    store
        .audit(
            "pull",
            json!({
                "ok": result.ok,
                "applied": result.envelopes_applied,
                "packages": result.packages_verified,
                "duplicates": result.duplicates_skipped,
                "errors": result.errors,
            }),
        )
        .await?;
    Ok(result)
}

async fn apply_envelope(
    store: &mut dyn SyncStore,
    client: &MasterSyncClient,
    key: &SigningKeyInfo,
    envelope: &SyncEnvelope,
    result: &mut PullResult,
) -> Result<()> {
    if store.inbound_seen(&envelope.event_id).await? {
        result.duplicates_skipped += 1;
        return Ok(());
    }

    if envelope.entity_type == "examination_package" {
        let package_id = envelope.entity_id.clone();
        download_and_verify_package(store, client, key, &package_id).await?;
        result.packages_verified += 1;
        let _ = client
            .ack_package(
                &package_id,
                envelope.content_sha256.as_deref().unwrap_or(""),
            )
            .await;
    }

    store
        .record_inbound(&envelope.event_id, &envelope.entity_type, &envelope.payload)
        .await?;
    result.envelopes_applied += 1;
    Ok(())
}

async fn download_and_verify_package(
    store: &mut dyn SyncStore,
    client: &MasterSyncClient,
    key: &SigningKeyInfo,
    package_id: &str,
) -> Result<()> {
    let bundle = client.download_package_json(package_id).await?;
    let payload_bytes = serde_json::to_vec(&bundle.payload)?;
    let part = package_part_path(store.sync_dir(), package_id);
    let offset = resume_offset(&part);
    if offset < payload_bytes.len() as u64 {
        write_chunk(&part, offset, &payload_bytes[offset as usize..])?;
    }
    let final_path = package_final_path(store.sync_dir(), package_id);
    if part.exists() {
        finalize_part(&part, &final_path)?;
    } else {
        std::fs::create_dir_all(final_path.parent().unwrap_or(Path::new(".")))?;
        std::fs::write(&final_path, &payload_bytes)?;
    }

    let manifest = &bundle.manifest;
    let version = manifest
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("0");
    let sha = manifest
        .get("content_sha256")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let canonical = canonical_json(&bundle.payload);
    let recomputed = content_sha256_str(&canonical);
    let sha_to_check = if sha.is_empty() {
        recomputed.as_str()
    } else {
        sha
    };

    let signature: PackageSignature =
        serde_json::from_value(bundle.signature.clone()).context("parse package signature")?;
    verify_package(
        key,
        package_id,
        version,
        sha_to_check,
        &signature,
        canonical.as_bytes(),
    )?;

    let stored_path = final_path
        .canonicalize()
        .unwrap_or_else(|_| {
            if final_path.is_absolute() {
                final_path.clone()
            } else {
                std::env::current_dir()
                    .map(|cwd| cwd.join(&final_path))
                    .unwrap_or_else(|_| final_path.clone())
            }
        });
    store
        .save_package_meta(
            package_id,
            version,
            sha_to_check,
            &stored_path.to_string_lossy(),
        )
        .await?;
    Ok(())
}

/// Download + verify a package even if its inbound envelope was already applied.
/// Used by Download reconcile so a centre can restore a package Cloud still offers.
pub async fn ensure_package(
    store: &mut dyn SyncStore,
    client: &MasterSyncClient,
    key: &SigningKeyInfo,
    package_id: &str,
) -> Result<()> {
    download_and_verify_package(store, client, key, package_id).await
}

/// Package IDs currently offered by Master for this centre (full manifest, no cursor).
pub async fn offered_package_ids(client: &MasterSyncClient) -> Result<Vec<String>> {
    let manifest = client.manifest(None).await?;
    let mut ids: Vec<String> = manifest
        .envelopes
        .iter()
        .filter(|e| e.entity_type == "examination_package")
        .map(|e| e.entity_id.clone())
        .collect();
    ids.sort();
    ids.dedup();
    Ok(ids)
}

pub async fn run_push(store: &mut dyn SyncStore, client: &MasterSyncClient) -> Result<PushResult> {
    let mut result = PushResult {
        master_reachable: client.probe_reachable().await,
        ..Default::default()
    };
    if !result.master_reachable {
        result.ok = false;
        result
            .errors
            .push("Master unreachable — outbound queue retained.".into());
        store.audit("push_offline", json!({ "ok": false })).await?;
        return Ok(result);
    }

    let due = store.list_outbound_due().await?;
    if due.is_empty() {
        result.ok = true;
        return Ok(result);
    }

    let events: Vec<Value> = due
        .iter()
        .map(|r| {
            json!({
                "event_id": r.event_id,
                "entity_type": r.entity_type,
                "payload": r.payload,
            })
        })
        .collect();

    match client.post_events(&events).await {
        Ok(ack) => {
            let acked: HashSet<Uuid> = ack.acked.into_iter().chain(ack.duplicates).collect();
            for mut rec in due {
                if acked.contains(&rec.event_id) {
                    mark_acked(&mut rec);
                    result.acked += 1;
                } else {
                    mark_retry(&mut rec, "not acknowledged by Master");
                    if rec.status == OutboundStatus::Dead {
                        result.dead += 1;
                    } else {
                        result.retried += 1;
                    }
                }
                store.upsert_outbound(&rec).await?;
            }
            result.ok = true;
        }
        Err(e) => {
            for mut rec in due {
                mark_retry(&mut rec, e.to_string());
                if rec.status == OutboundStatus::Dead {
                    result.dead += 1;
                } else {
                    result.retried += 1;
                }
                store.upsert_outbound(&rec).await?;
            }
            result.ok = false;
            result.errors.push(e.to_string());
        }
    }

    store
        .audit(
            "push",
            json!({
                "ok": result.ok,
                "acked": result.acked,
                "retried": result.retried,
                "dead": result.dead,
            }),
        )
        .await?;
    Ok(result)
}

pub async fn enqueue_centre_event(
    store: &mut dyn SyncStore,
    entity_type: &str,
    payload: Value,
) -> Result<OutboundRecord> {
    let rec = enqueue_outbound(Uuid::new_v4(), entity_type, payload);
    store.upsert_outbound(&rec).await?;
    store
        .audit(
            "enqueue",
            json!({ "event_id": rec.event_id, "entity_type": entity_type }),
        )
        .await?;
    Ok(rec)
}

pub async fn retry_outbound(
    store: &mut dyn SyncStore,
    event_id: &Uuid,
) -> Result<OutboundRecord> {
    let mut rec = store
        .get_outbound(event_id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("outbound event not found"))?;
    if rec.status != OutboundStatus::Dead && rec.status != OutboundStatus::Pending {
        bail!("only pending/dead events can be retried");
    }
    requeue_dead(&mut rec);
    store.upsert_outbound(&rec).await?;
    Ok(rec)
}

pub async fn status_from_store(
    store: &dyn SyncStore,
    master_base_url: Option<&str>,
    configured: bool,
) -> Result<SyncEngineStatus> {
    let all = store.list_outbound_all().await.unwrap_or_default();
    let packages = store.list_packages().await?.len() as u32;
    Ok(SyncEngineStatus {
        schema_version: SCHEMA_VERSION,
        configured,
        master_base_url: master_base_url.map(|s| s.to_string()),
        checkpoint_master_to_centre: store.get_checkpoint("master_to_centre").await?,
        outbound_pending: all
            .iter()
            .filter(|r| r.status == OutboundStatus::Pending)
            .count() as u32,
        outbound_dead: all
            .iter()
            .filter(|r| r.status == OutboundStatus::Dead)
            .count() as u32,
        packages,
    })
}

pub async fn apply_inbound_idempotent(
    store: &mut dyn SyncStore,
    event_id: Uuid,
    entity_type: &str,
    payload: Value,
) -> Result<bool> {
    if store.inbound_seen(&event_id).await? {
        return Ok(false);
    }
    store.record_inbound(&event_id, entity_type, &payload).await?;
    Ok(true)
}

/// In-memory store for tests.
#[derive(Default)]
pub struct MemorySyncStore {
    pub dir: PathBuf,
    checkpoints: std::collections::HashMap<String, String>,
    inbound: HashSet<Uuid>,
    outbound: std::collections::HashMap<Uuid, OutboundRecord>,
    packages: Vec<Value>,
    audit: Vec<Value>,
}

impl MemorySyncStore {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            ..Default::default()
        }
    }
}

#[async_trait]
impl SyncStore for MemorySyncStore {
    async fn get_checkpoint(&self, channel: &str) -> Result<Option<String>> {
        Ok(self.checkpoints.get(channel).cloned())
    }
    async fn set_checkpoint(&mut self, channel: &str, cursor: &str) -> Result<()> {
        self.checkpoints.insert(channel.into(), cursor.into());
        Ok(())
    }
    async fn inbound_seen(&self, event_id: &Uuid) -> Result<bool> {
        Ok(self.inbound.contains(event_id))
    }
    async fn record_inbound(
        &mut self,
        event_id: &Uuid,
        _entity_type: &str,
        _payload: &Value,
    ) -> Result<()> {
        self.inbound.insert(*event_id);
        Ok(())
    }
    async fn list_outbound_due(&self) -> Result<Vec<OutboundRecord>> {
        Ok(self
            .outbound
            .values()
            .filter(|r| r.status == OutboundStatus::Pending)
            .cloned()
            .collect())
    }
    async fn list_outbound_all(&self) -> Result<Vec<OutboundRecord>> {
        Ok(self.outbound.values().cloned().collect())
    }
    async fn upsert_outbound(&mut self, record: &OutboundRecord) -> Result<()> {
        self.outbound.insert(record.event_id, record.clone());
        Ok(())
    }
    async fn get_outbound(&self, event_id: &Uuid) -> Result<Option<OutboundRecord>> {
        Ok(self.outbound.get(event_id).cloned())
    }
    async fn save_package_meta(
        &mut self,
        package_id: &str,
        version: &str,
        sha256: &str,
        path: &str,
    ) -> Result<()> {
        self.packages.push(json!({
            "package_id": package_id,
            "version": version,
            "sha256": sha256,
            "path": path,
            "status": "verified",
        }));
        Ok(())
    }
    async fn list_packages(&self) -> Result<Vec<Value>> {
        Ok(self.packages.clone())
    }
    async fn audit(&mut self, action: &str, detail: Value) -> Result<()> {
        self.audit
            .push(json!({ "action": action, "detail": detail }));
        Ok(())
    }
    async fn list_audit(&self, limit: usize) -> Result<Vec<Value>> {
        Ok(self.audit.iter().rev().take(limit).cloned().collect())
    }
    fn sync_dir(&self) -> &Path {
        &self.dir
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn duplicate_inbound_skipped() {
        let dir = tempdir().unwrap();
        let mut store = MemorySyncStore::new(dir.path().to_path_buf());
        let id = Uuid::new_v4();
        assert!(
            apply_inbound_idempotent(&mut store, id, "config", json!({}))
                .await
                .unwrap()
        );
        assert!(
            !apply_inbound_idempotent(&mut store, id, "config", json!({}))
                .await
                .unwrap()
        );
    }
}

//! Phase 12 — Master↔Centre synchronization engine.

mod client;
mod download;
mod engine;
mod package_seal;
mod queue;
mod verify;

pub use client::{
    MasterCentreIdentity, MasterCentreInfo, MasterServerInfo, MasterSyncClient, SyncClientConfig,
};
pub use download::{consume_part, package_part_path, resume_offset, write_chunk};
pub use engine::{
    apply_inbound_idempotent, enqueue_centre_event, ensure_package, offered_package_ids,
    pull_result_summary, retry_outbound, run_pull, run_push, status_from_store, MemorySyncStore,
    PullResult, PushResult, SyncEngineStatus, SyncStore,
};
pub use package_seal::{
    migrate_plaintext_packages, read_package_file, read_package_json, set_package_key,
    write_package_file,
};
pub use queue::{
    enqueue_outbound, mark_acked, mark_dead, mark_retry, next_retry_delay, OutboundRecord,
    OutboundStatus,
};
pub use verify::{
    canonical_json, content_sha256_bytes, content_sha256_str, verify_ed25519, verify_package,
    SigningKeyInfo,
};

pub const SCHEMA_VERSION: u32 = 1;
pub const MAX_OUTBOUND_ATTEMPTS: u32 = 8;

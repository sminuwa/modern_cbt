use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SyncStream {
    // Centre → Master
    Attendance,
    Answers,
    Scores,
    Incidents,
    Health,
    Inventory,
    // Master → Centre
    Packages,
    Authorizations,
    Config,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SyncDirection {
    MasterToCentre,
    CentreToMaster,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SyncEnvelope {
    pub schema_version: u32,
    pub event_id: Uuid,
    pub entity_type: String,
    pub entity_id: String,
    pub direction: SyncDirection,
    pub content_sha256: Option<String>,
    pub updated_at: String,
    pub payload: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OutboxEvent {
    pub event_id: Uuid,
    pub centre_id: Uuid,
    pub stream: SyncStream,
    #[serde(rename = "type")]
    pub event_type: String,
    pub occurred_at: String,
    pub payload: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SyncCheckpoint {
    pub centre_id: Uuid,
    pub stream: SyncStream,
    pub high_water_event_id: Uuid,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ManifestResponse {
    pub schema_version: u32,
    pub next_cursor: Option<String>,
    pub envelopes: Vec<SyncEnvelope>,
}

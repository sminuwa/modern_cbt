use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::MAX_OUTBOUND_ATTEMPTS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OutboundStatus {
    Pending,
    InFlight,
    Acked,
    Dead,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutboundRecord {
    pub event_id: Uuid,
    pub entity_type: String,
    pub payload: Value,
    pub status: OutboundStatus,
    pub attempts: u32,
    pub next_retry_at: Option<String>,
    pub last_error: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

pub fn enqueue_outbound(
    event_id: Uuid,
    entity_type: impl Into<String>,
    payload: Value,
) -> OutboundRecord {
    let now = Utc::now().to_rfc3339();
    OutboundRecord {
        event_id,
        entity_type: entity_type.into(),
        payload,
        status: OutboundStatus::Pending,
        attempts: 0,
        next_retry_at: Some(now.clone()),
        last_error: None,
        created_at: now.clone(),
        updated_at: now,
    }
}

pub fn next_retry_delay(attempts: u32) -> Duration {
    // Exponential: 2^attempts seconds, capped at 15 minutes.
    let secs = 2u64.saturating_pow(attempts.min(10)).min(900);
    Duration::seconds(secs as i64)
}

pub fn mark_retry(record: &mut OutboundRecord, error: impl Into<String>) {
    record.attempts += 1;
    record.last_error = Some(error.into());
    record.updated_at = Utc::now().to_rfc3339();
    if record.attempts >= MAX_OUTBOUND_ATTEMPTS {
        record.status = OutboundStatus::Dead;
        record.next_retry_at = None;
    } else {
        record.status = OutboundStatus::Pending;
        let when = Utc::now() + next_retry_delay(record.attempts);
        record.next_retry_at = Some(when.to_rfc3339());
    }
}

pub fn mark_acked(record: &mut OutboundRecord) {
    record.status = OutboundStatus::Acked;
    record.next_retry_at = None;
    record.last_error = None;
    record.updated_at = Utc::now().to_rfc3339();
}

pub fn mark_dead(record: &mut OutboundRecord, error: impl Into<String>) {
    record.status = OutboundStatus::Dead;
    record.last_error = Some(error.into());
    record.next_retry_at = None;
    record.updated_at = Utc::now().to_rfc3339();
}

/// Requeue a dead-letter for another attempt cycle.
pub fn requeue_dead(record: &mut OutboundRecord) {
    record.status = OutboundStatus::Pending;
    record.attempts = 0;
    record.last_error = None;
    let now = Utc::now().to_rfc3339();
    record.next_retry_at = Some(now.clone());
    record.updated_at = now;
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn retries_then_dead() {
        let mut rec = enqueue_outbound(Uuid::new_v4(), "attendance", json!({}));
        for _ in 0..MAX_OUTBOUND_ATTEMPTS {
            mark_retry(&mut rec, "network down");
        }
        assert_eq!(rec.status, OutboundStatus::Dead);
        requeue_dead(&mut rec);
        assert_eq!(rec.status, OutboundStatus::Pending);
        assert_eq!(rec.attempts, 0);
    }

    #[test]
    fn ack_preserves_event() {
        let mut rec = enqueue_outbound(Uuid::new_v4(), "submission", json!({"n": 1}));
        mark_acked(&mut rec);
        assert_eq!(rec.status, OutboundStatus::Acked);
        assert!(rec.payload.get("n").is_some());
    }
}

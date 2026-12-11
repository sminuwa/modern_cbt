use cbt_common::error::ApiErrorBody;
use cbt_common::package::{ExaminationPackageManifest, StudentExamItem, StudentOption};
use cbt_common::sync::{OutboxEvent, SyncStream};
use serde_json::json;
use uuid::Uuid;

#[test]
fn api_error_roundtrip_matches_contract_shape() {
    let body = ApiErrorBody::new("validation_failed", "Invalid field");
    let value = serde_json::to_value(&body).unwrap();

    assert!(value["error"]["code"].as_str().unwrap().chars().all(|c| {
        c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'
    }));
    assert!(value["error"]["message"].is_string());
    assert!(value["error"]["request_id"].is_string());

    let parsed: ApiErrorBody = serde_json::from_value(value).unwrap();
    assert_eq!(parsed.error.code, "validation_failed");
}

#[test]
fn student_exam_item_cannot_serialize_answer_keys() {
    let item = StudentExamItem {
        question_id: Uuid::new_v4(),
        stem: "What is 2 + 2?".into(),
        options: vec![
            StudentOption {
                id: "a".into(),
                label: "3".into(),
            },
            StudentOption {
                id: "b".into(),
                label: "4".into(),
            },
        ],
    };

    let value = serde_json::to_value(&item).unwrap();
    let obj = value.as_object().unwrap();
    assert!(!obj.contains_key("correct_option"));
    assert!(!obj.contains_key("answer_key"));
    assert!(!obj.contains_key("marks"));
}

#[test]
fn package_manifest_requires_student_safe_flag() {
    let manifest = ExaminationPackageManifest {
        package_id: Uuid::new_v4(),
        examination_id: Uuid::new_v4(),
        college_id: Uuid::new_v4(),
        version: "1.0.0".into(),
        content_sha256: "a".repeat(64),
        created_at: "2026-12-05T12:00:00Z".into(),
        student_safe: true,
        title: Some("CSC 101".into()),
        assigned_centre_ids: vec![],
    };

    let value = serde_json::to_value(&manifest).unwrap();
    assert_eq!(value["student_safe"], true);
    assert_eq!(value["version"], "1.0.0");
}

#[test]
fn outbox_event_includes_stream_and_event_id() {
    let event = OutboxEvent {
        event_id: Uuid::new_v4(),
        centre_id: Uuid::new_v4(),
        stream: SyncStream::Answers,
        event_type: "answer_batch".into(),
        occurred_at: "2026-12-05T12:00:00Z".into(),
        payload: json!({ "count": 3 }),
        idempotency_key: Some(Uuid::new_v4()),
    };

    let value = serde_json::to_value(&event).unwrap();
    assert_eq!(value["stream"], "answers");
    assert_eq!(value["type"], "answer_batch");
    assert!(value["event_id"].is_string());
}

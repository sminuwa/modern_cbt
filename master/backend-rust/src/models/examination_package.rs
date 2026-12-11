use laravel::db::Json;
use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct ExaminationPackage {
    pub id: Uuid,
    pub college_id: Uuid,
    pub examination_id: Uuid,
    pub version: String,
    pub status: String,
    pub title: String,
    pub duration_minutes: i32,
    pub item_count: i32,
    pub candidate_safe: bool,
    pub content_sha256: String,
    pub manifest: Json<Value>,
    pub signature: Json<Value>,
    pub payload: Json<Value>,
    pub assigned_centres: Option<Json<Value>>,
    pub created_by: Option<i64>,
    pub distributed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

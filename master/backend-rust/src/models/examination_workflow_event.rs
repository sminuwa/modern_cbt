use laravel::db::Json;
use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct ExaminationWorkflowEvent {
    pub id: Uuid,
    pub college_id: Uuid,
    pub examination_id: Uuid,
    pub actor_user_id: Option<i64>,
    pub from_status: Option<String>,
    pub to_status: String,
    pub action: String,
    pub notes: Option<String>,
    pub meta: Option<Json<Value>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

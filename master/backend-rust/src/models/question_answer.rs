use laravel::db::Json;
use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct QuestionAnswer {
    pub id: Uuid,
    pub question_id: Uuid,
    pub payload: Json<Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

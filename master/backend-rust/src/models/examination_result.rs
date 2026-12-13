use laravel::db::Json;
use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct ExaminationResult {
    pub id: Uuid,
    pub college_id: Uuid,
    pub examination_id: Uuid,
    pub package_id: Uuid,
    pub centre_id: Option<Uuid>,
    pub candidate_number: String,
    pub candidate_name: Option<String>,
    pub attempt_status: String,
    pub raw_score: Decimal,
    pub total_marks: Decimal,
    pub percentage: Option<Decimal>,
    pub pass: Option<bool>,
    pub grade: Option<String>,
    pub status: String,
    pub answers: Json<Value>,
    pub question_scores: Json<Value>,
    pub marked_for_review: Option<Json<Value>>,
    pub scoring_version: String,
    pub scored_at: Timestamp,
    pub approved_at: Option<Timestamp>,
    pub approved_by: Option<i64>,
    pub published_at: Option<Timestamp>,
    pub published_by: Option<i64>,
    pub inbound_event_id: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

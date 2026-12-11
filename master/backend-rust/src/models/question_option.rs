use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct QuestionOption {
    pub id: Uuid,
    pub question_id: Uuid,
    pub label: Option<String>,
    pub content: String,
    pub sort_order: i16,
    pub is_correct: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct QuestionMedia {
    pub id: Uuid,
    pub question_id: Uuid,
    pub disk: String,
    pub path: String,
    pub url: Option<String>,
    pub mime: Option<String>,
    pub alt: Option<String>,
    pub sort_order: i16,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

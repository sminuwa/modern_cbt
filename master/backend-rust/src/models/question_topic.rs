use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct QuestionTopic {
    pub id: Uuid,
    pub college_id: Uuid,
    pub bank_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub parent_id: Option<Uuid>,
    pub name: String,
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

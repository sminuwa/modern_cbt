use laravel::model::{HasMany, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Question, QuestionTopic};

#[model]
pub struct QuestionBank {
    pub id: Uuid,
    pub college_id: Uuid,
    pub department_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub name: String,
    pub description: Option<String>,
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "bank_id")]
    pub questions: HasMany<Question>,

    #[has_many(foreign_key = "bank_id")]
    pub topics: HasMany<QuestionTopic>,
}

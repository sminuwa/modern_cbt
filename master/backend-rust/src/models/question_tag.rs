use laravel::model::{BelongsToMany, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::Question;

#[model]
pub struct QuestionTag {
    pub id: Uuid,
    pub college_id: Uuid,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many(
        table = "question_tag",
        foreign_join_key = "question_tag_id",
        related_join_key = "question_id"
    )]
    pub questions: BelongsToMany<Question>,
}

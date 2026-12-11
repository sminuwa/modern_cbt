use laravel::db::Json;
use laravel::model::{BelongsTo, BelongsToMany, HasMany, HasOne, model};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::{
    Course, QuestionAnswer, QuestionBank, QuestionMedia, QuestionOption, QuestionTag, QuestionTopic,
};

#[model]
pub struct Question {
    pub id: Uuid,
    pub college_id: Uuid,
    pub bank_id: Uuid,
    pub department_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub topic_id: Option<Uuid>,
    pub root_question_id: Option<Uuid>,
    pub author_user_id: Option<i64>,
    pub reviewed_by: Option<i64>,
    #[column("type")]
    pub question_type: String,
    pub stem: String,
    pub stem_format: String,
    pub marks: Decimal,
    pub difficulty: String,
    pub explanation: Option<String>,
    pub status: String,
    pub version: i32,
    pub is_latest: bool,
    pub is_locked: bool,
    pub reviewed_at: Option<Timestamp>,
    pub meta: Option<Json<Value>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "bank_id")]
    pub bank: BelongsTo<QuestionBank>,

    #[belongs_to(foreign_key = "course_id")]
    pub course: BelongsTo<Option<Course>>,

    #[belongs_to(foreign_key = "topic_id")]
    pub topic: BelongsTo<Option<QuestionTopic>>,

    #[has_many(foreign_key = "question_id")]
    pub options: HasMany<QuestionOption>,

    #[has_one(foreign_key = "question_id")]
    pub answer: HasOne<Option<QuestionAnswer>>,

    #[has_many(foreign_key = "question_id")]
    pub media: HasMany<QuestionMedia>,

    #[belongs_to_many(
        table = "question_tag",
        foreign_join_key = "question_id",
        related_join_key = "question_tag_id"
    )]
    pub tags: BelongsToMany<QuestionTag>,
}

use laravel::db::Json;
use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::{QuestionBank, QuestionTopic};

#[model]
pub struct ExaminationPool {
    pub id: Uuid,
    pub examination_id: Uuid,
    pub section_id: Option<Uuid>,
    pub bank_id: Option<Uuid>,
    pub topic_id: Option<Uuid>,
    pub difficulty: Option<String>,
    pub pick_count: i16,
    pub marks_each: Option<Decimal>,
    pub title: Option<String>,
    pub filters: Option<Json<Value>>,
    pub sort_order: i16,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "bank_id")]
    pub bank: BelongsTo<Option<QuestionBank>>,

    #[belongs_to(foreign_key = "topic_id")]
    pub topic: BelongsTo<Option<QuestionTopic>>,
}

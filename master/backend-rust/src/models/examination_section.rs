use laravel::model::{HasMany, model};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{ExaminationItem, ExaminationPool};

#[model]
pub struct ExaminationSection {
    pub id: Uuid,
    pub examination_id: Uuid,
    pub title: String,
    pub instructions: Option<String>,
    pub sort_order: i16,
    pub marks: Option<Decimal>,
    pub shuffle_questions: bool,
    pub shuffle_options: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "section_id")]
    pub items: HasMany<ExaminationItem>,

    #[has_many(foreign_key = "section_id")]
    pub pools: HasMany<ExaminationPool>,
}

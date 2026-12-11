use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::Question;

#[model]
pub struct ExaminationItem {
    pub id: Uuid,
    pub examination_id: Uuid,
    pub section_id: Option<Uuid>,
    pub question_id: Uuid,
    pub sort_order: i16,
    pub marks: Option<Decimal>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "question_id")]
    pub question: BelongsTo<Question>,
}

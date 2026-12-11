use laravel::db::Json;
use laravel::model::{HasMany, model};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::{ExaminationItem, ExaminationPool, ExaminationSection};

#[model]
pub struct Examination {
    pub id: Uuid,
    pub college_id: Uuid,
    pub course_id: Option<Uuid>,
    pub department_id: Option<Uuid>,
    pub session_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub title: String,
    pub purpose: String,
    pub description: Option<String>,
    pub instructions: Option<String>,
    pub duration_minutes: i32,
    pub starts_at: Option<Timestamp>,
    pub ends_at: Option<Timestamp>,
    pub total_marks: Decimal,
    pub negative_marking: bool,
    pub negative_mark_value: Decimal,
    pub attempt_limit: i16,
    pub shuffle_questions: bool,
    pub shuffle_options: bool,
    pub status: String,
    pub return_reason: Option<String>,
    pub review_notes: Option<String>,
    pub created_by: Option<i64>,
    pub updated_by: Option<i64>,
    pub reviewed_by: Option<i64>,
    pub reviewed_at: Option<Timestamp>,
    pub approved_by: Option<i64>,
    pub approved_at: Option<Timestamp>,
    pub published_by: Option<i64>,
    pub published_at: Option<Timestamp>,
    pub published_version: Option<String>,
    pub content_sha256: Option<String>,
    pub eligibility: Option<Json<Value>>,
    pub assigned_centres: Option<Json<Value>>,
    pub meta: Option<Json<Value>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "examination_id")]
    pub sections: HasMany<ExaminationSection>,

    #[has_many(foreign_key = "examination_id")]
    pub items: HasMany<ExaminationItem>,

    #[has_many(foreign_key = "examination_id")]
    pub pools: HasMany<ExaminationPool>,
}

impl Examination {
    pub fn is_editable(&self) -> bool {
        matches!(self.status.as_str(), "draft" | "returned")
    }
}

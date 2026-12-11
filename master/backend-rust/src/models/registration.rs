use laravel::db::Json;
use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::{
    AcademicSession, Candidate, Course, Examination, Semester,
};

#[model]
pub struct Registration {
    pub id: Uuid,
    pub college_id: Uuid,
    pub candidate_id: Uuid,
    pub mode: String,
    pub label: Option<String>,
    pub examination_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub session_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub status: String,
    pub registered_at: Option<Timestamp>,
    pub meta: Option<Json<Value>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "candidate_id")]
    pub candidate: BelongsTo<Candidate>,

    #[belongs_to(foreign_key = "course_id")]
    pub course: BelongsTo<Option<Course>>,

    #[belongs_to(foreign_key = "session_id")]
    pub session: BelongsTo<Option<AcademicSession>>,

    #[belongs_to(foreign_key = "semester_id")]
    pub semester: BelongsTo<Option<Semester>>,

    #[belongs_to(foreign_key = "examination_id")]
    pub examination: BelongsTo<Option<Examination>>,
}

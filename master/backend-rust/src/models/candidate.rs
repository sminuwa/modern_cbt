use laravel::db::Json;
use laravel::model::{BelongsTo, HasMany, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::{
    AcademicLevel, AcademicSession, Department, Programme, Registration,
};

#[model]
pub struct Candidate {
    pub id: Uuid,
    pub college_id: Uuid,
    pub department_id: Option<Uuid>,
    pub programme_id: Option<Uuid>,
    pub level_id: Option<Uuid>,
    pub entry_session_id: Option<Uuid>,
    pub candidate_number: String,
    pub candidate_type: String,
    pub first_name: String,
    pub last_name: String,
    pub other_names: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub gender: Option<String>,
    pub status: String,
    pub meta: Option<Json<Value>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "department_id")]
    pub department: BelongsTo<Option<Department>>,

    #[belongs_to(foreign_key = "programme_id")]
    pub programme: BelongsTo<Option<Programme>>,

    #[belongs_to(foreign_key = "level_id")]
    pub level: BelongsTo<Option<AcademicLevel>>,

    #[belongs_to(foreign_key = "entry_session_id")]
    pub entry_session: BelongsTo<Option<AcademicSession>>,

    #[has_many(foreign_key = "candidate_id")]
    pub registrations: HasMany<Registration>,
}

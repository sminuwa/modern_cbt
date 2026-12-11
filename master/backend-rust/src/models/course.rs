use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct Course {
    pub id: Uuid,
    pub college_id: Uuid,
    pub department_id: Option<Uuid>,
    pub programme_id: Option<Uuid>,
    pub level_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub code: String,
    pub name: String,
    pub credit_units: Option<i16>,
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

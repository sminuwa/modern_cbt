use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

#[model(table = "academic_sessions")]
pub struct AcademicSession {
    pub id: Uuid,
    pub college_id: Uuid,
    pub code: String,
    pub name: String,
    pub starts_on: Option<Date>,
    pub ends_on: Option<Date>,
    pub is_current: bool,
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

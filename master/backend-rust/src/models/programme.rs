use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct Programme {
    pub id: Uuid,
    pub college_id: Uuid,
    pub department_id: Option<Uuid>,
    pub code: String,
    pub name: String,
    pub award: Option<String>,
    pub duration_years: Option<i16>,
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

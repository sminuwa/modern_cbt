use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct Department {
    pub id: Uuid,
    pub college_id: Uuid,
    pub faculty_id: Option<Uuid>,
    pub school_id: Option<Uuid>,
    pub code: String,
    pub name: String,
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

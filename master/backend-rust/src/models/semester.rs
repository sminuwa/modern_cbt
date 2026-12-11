use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct Semester {
    pub id: Uuid,
    pub college_id: Uuid,
    pub name: String,
    pub sequence: i16,
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

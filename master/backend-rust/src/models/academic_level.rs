use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "academic_levels")]
pub struct AcademicLevel {
    pub id: Uuid,
    pub college_id: Uuid,
    pub code: String,
    pub name: String,
    pub sequence: i16,
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

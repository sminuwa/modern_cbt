use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::College;

#[model(table = "centre_college")]
pub struct CentreCollegeAuthorization {
    pub id: Uuid,
    pub centre_id: Uuid,
    pub college_id: Uuid,
    pub status: String,
    pub authorized_by: Option<i64>,
    pub authorized_at: Option<Timestamp>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "college_id")]
    pub college: BelongsTo<College>,
}

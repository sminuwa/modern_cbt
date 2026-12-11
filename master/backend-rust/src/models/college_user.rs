use laravel::model::{BelongsTo, HasMany, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{College, CollegeUserRole, User};

#[model(table = "college_user")]
pub struct CollegeUser {
    pub id: Uuid,
    pub college_id: Uuid,
    pub user_id: i64,
    pub status: String,
    pub staff_number: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub college: BelongsTo<College>,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many(foreign_key = "college_user_id")]
    pub role_assignments: HasMany<CollegeUserRole>,
}

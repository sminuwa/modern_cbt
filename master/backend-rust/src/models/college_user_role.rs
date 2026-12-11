use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{CollegeUser, Role};

#[model(table = "college_user_role")]
pub struct CollegeUserRole {
    pub id: Uuid,
    pub college_user_id: Uuid,
    pub role_id: Uuid,
    pub department_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "college_user_id")]
    pub membership: BelongsTo<CollegeUser>,
    #[belongs_to]
    pub role: BelongsTo<Role>,
}

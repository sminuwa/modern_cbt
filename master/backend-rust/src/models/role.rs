use laravel::model::{BelongsToMany, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::Permission;

#[model]
pub struct Role {
    pub id: Uuid,
    pub college_id: Option<Uuid>,
    pub name: String,
    pub slug: String,
    pub is_system: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many(
        table = "permission_role",
        foreign_join_key = "role_id",
        related_join_key = "permission_id"
    )]
    pub permissions: BelongsToMany<Permission>,
}

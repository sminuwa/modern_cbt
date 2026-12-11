use laravel::model::{BelongsToMany, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::Role;

#[model]
pub struct Permission {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub group: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many(
        table = "permission_role",
        foreign_join_key = "permission_id",
        related_join_key = "role_id"
    )]
    pub roles: BelongsToMany<Role>,
}

use laravel::db::Json;
use laravel::model::{HasMany, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::{CentreCollegeAuthorization, CentreServer};

#[model(table = "examination_centres")]
pub struct ExaminationCentre {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    #[column("type")]
    pub centre_type: String,
    pub owner_college_id: Option<Uuid>,
    pub admin_user_id: Option<i64>,
    pub city: Option<String>,
    pub country: Option<String>,
    pub address: Option<String>,
    pub capacity: i32,
    pub status: String,
    pub sync_status: String,
    pub last_seen_at: Option<Timestamp>,
    pub approved_at: Option<Timestamp>,
    pub activated_at: Option<Timestamp>,
    pub meta: Option<Json<Value>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "centre_id")]
    pub authorizations: HasMany<CentreCollegeAuthorization>,

    #[has_many(foreign_key = "centre_id")]
    pub servers: HasMany<CentreServer>,
}

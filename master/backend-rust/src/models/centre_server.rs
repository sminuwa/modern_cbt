use laravel::db::Json;
use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct CentreServer {
    pub id: Uuid,
    pub centre_id: Uuid,
    pub server_code: String,
    pub hostname: Option<String>,
    pub device_identity: Option<String>,
    pub software_version: Option<String>,
    pub client_id: String,
    #[serde(skip)]
    pub client_secret_hash: String,
    pub status: String,
    pub activated_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub last_heartbeat_at: Option<Timestamp>,
    pub meta: Option<Json<Value>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

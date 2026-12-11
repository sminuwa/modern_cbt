use laravel::db::Json;
use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct CentreSyncInboundEvent {
    #[key]
    pub event_id: Uuid,
    pub centre_id: Uuid,
    pub server_id: Option<Uuid>,
    pub entity_type: String,
    pub payload: Json<Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

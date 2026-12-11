use laravel::prelude::*;
use serde_json::json;

use crate::support::api_error::contract_error_example;

pub async fn health() -> Json<serde_json::Value> {
    Json(json!({ "status": "ok", "service": "cbt-master", "stack": "laravel-rust" }))
}

pub async fn contract_error() -> Json<serde_json::Value> {
    contract_error_example()
}

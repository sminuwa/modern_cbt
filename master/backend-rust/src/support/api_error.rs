//! Master OpenAPI-compatible error envelope.
//!
//! Shape matches `shared` / PHP `ApiErrorBody`:
//! `{ "error": { "code", "message", "request_id", "details": [] } }`

use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;
use serde_json::json;

#[derive(Debug, Serialize)]
pub struct ApiErrorBody {
    pub error: ApiError,
}

#[derive(Debug, Serialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
    pub request_id: Uuid,
    pub details: Vec<serde_json::Value>,
}

impl ApiErrorBody {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            error: ApiError {
                code: code.into(),
                message: message.into(),
                request_id: laravel::str::uuid7(),
                details: Vec::new(),
            },
        }
    }
}

pub fn json_error(status: StatusCode, code: impl Into<String>, message: impl Into<String>) -> Response {
    (
        status,
        Json(ApiErrorBody::new(code, message)),
    )
        .into_response()
}

pub fn contract_error_example() -> Json<serde_json::Value> {
    Json(json!({
        "error": {
            "code": "answer_key_forbidden",
            "message": "Candidate APIs never expose examination answer keys",
            "request_id": laravel::str::uuid7(),
            "details": []
        }
    }))
}

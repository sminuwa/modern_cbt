//! Local admin authentication for Centre Manager ↔ Runtime.
//!
//! Candidate / workstation traffic must never receive these credentials.
//! Admin routes expect `Authorization: Bearer <ADMIN_TOKEN>`.

use axum::{
    extract::{FromRef, FromRequestParts},
    http::{header::AUTHORIZATION, request::Parts, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use cbt_common::error::ApiErrorBody;

#[derive(Clone, Debug)]
pub struct AdminToken(pub String);

impl AdminToken {
    pub fn new(token: impl Into<String>) -> Self {
        Self(token.into())
    }

    pub fn matches(&self, presented: &str) -> bool {
        !self.0.is_empty() && constant_time_eq(self.0.as_bytes(), presented.as_bytes())
    }
}

/// Extractor: validates AdminBearer against `AdminToken` available via `FromRef` on router state.
pub struct AdminAuth;

pub struct AdminAuthRejection;

impl IntoResponse for AdminAuthRejection {
    fn into_response(self) -> Response {
        (
            StatusCode::UNAUTHORIZED,
            Json(ApiErrorBody::new(
                "admin_unauthorized",
                "Valid AdminBearer required for this endpoint",
            )),
        )
            .into_response()
    }
}

impl<S> FromRequestParts<S> for AdminAuth
where
    S: Send + Sync,
    AdminToken: FromRef<S>,
{
    type Rejection = AdminAuthRejection;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let expected = AdminToken::from_ref(state);

        let header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or(AdminAuthRejection)?;

        let presented = header
            .strip_prefix("Bearer ")
            .or_else(|| header.strip_prefix("bearer "))
            .ok_or(AdminAuthRejection)?;

        if expected.matches(presented) {
            Ok(AdminAuth)
        } else {
            Err(AdminAuthRejection)
        }
    }
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_match() {
        let t = AdminToken::new("secret");
        assert!(t.matches("secret"));
        assert!(!t.matches("Secret"));
        assert!(!t.matches(""));
    }
}

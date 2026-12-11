//! Tenant header check: `X-College-Id` must match route `{college}` when both present.

use laravel::http::Request;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::support::api_error::json_error;

pub fn college_header_matches(request: &Request, college_id: &Uuid) -> Result<(), Response> {
    let Some(header) = request.header("X-College-Id") else {
        return Ok(());
    };
    let Ok(header_id) = header.parse::<Uuid>() else {
        return Err(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "tenant_mismatch",
            "X-College-Id is not a valid UUID",
        ));
    };
    if &header_id != college_id {
        return Err(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "tenant_mismatch",
            "X-College-Id must match route college id",
        ));
    }
    Ok(())
}

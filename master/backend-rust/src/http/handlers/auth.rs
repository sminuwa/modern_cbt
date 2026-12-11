use laravel::auth::Authenticated;
use laravel::hash::{self, Password};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use laravel_sanctum::HasApiTokens;
use serde_json::json;

use crate::models::User;
use crate::support::api_error::json_error;
use crate::support::{audit, rbac};

#[laravel::input]
#[validate(anyone)]
pub struct LoginRequest {
    #[validate(required, email)]
    #[transform(lowercase)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
}

pub async fn login(input: ValidRequest<LoginRequest>) -> laravel::Result<Response> {
    let request = input.request();
    let form = &*input;

    let user = User::query()
        .filter(User::email.eq(&form.email))
        .first()
        .await?;

    let Some(user) = user else {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_credentials",
            "The provided credentials are incorrect.",
        ));
    };

    if !hash::check(&form.password, &user.password).await {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_credentials",
            "The provided credentials are incorrect.",
        ));
    }

    if user.status != "active" {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "forbidden",
            "User account is not active.",
        ));
    }

    let token = user.create_token("master-ui").await?;

    let _ = audit::record(
        "auth.login",
        Some(&user),
        None,
        Some("User"),
        Some(user.id.to_string()),
        None,
        Some(request),
    )
    .await;

    Ok(Json(json!({
        "data": {
            "token": token.plain_text_token,
            "token_type": "Bearer",
            "user": {
                "id": user.id,
                "uuid": user.uuid,
                "name": user.name,
                "email": user.email,
                "is_platform_admin": user.is_platform_admin,
            }
        }
    }))
    .into_response())
}

pub async fn me(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    let colleges = rbac::me_colleges_payload(&user).await?;
    Ok(Json(json!({
        "data": {
            "id": user.id,
            "uuid": user.uuid,
            "name": user.name,
            "email": user.email,
            "is_platform_admin": user.is_platform_admin,
            "colleges": colleges,
        }
    })))
}

pub async fn logout(
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Json<serde_json::Value>> {
    if let Some(token) = user.current_access_token() {
        token.delete().await?;
    }
    Ok(Json(json!({ "data": { "ok": true } })))
}

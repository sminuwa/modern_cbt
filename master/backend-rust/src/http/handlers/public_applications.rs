//! Public institution applications — no auth; creates active colleges immediately.

use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::models::College;
use crate::support::api_error::json_error;

fn slugify(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in raw.trim().chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            out.push(lower);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

fn college_summary(c: &College) -> serde_json::Value {
    json!({
        "id": c.id,
        "code": c.code,
        "name": c.name,
        "slug": c.slug,
        "status": c.status,
        "city": c.city,
        "country": c.country,
    })
}

#[laravel::input]
#[validate(anyone)]
pub struct StoreInstitutionApplication {
    #[validate(required, max_length(255))]
    pub institution_name: String,
    #[validate(required, max_length(32))]
    pub institution_code: String,
    pub city: Option<String>,
    pub country: Option<String>,
    pub website: Option<String>,
    #[validate(required, max_length(255))]
    pub contact_name: String,
    #[validate(required, email, max_length(255))]
    #[transform(lowercase)]
    pub contact_email: String,
    pub contact_phone: Option<String>,
    pub notes: Option<String>,
}

/// `POST /api/v1/public/institution-applications`
///
/// Creates a college with `status = active` immediately (no admin approval wait).
/// Exam venue / runtime credentials are still provisioned later by platform staff.
pub async fn store_institution_application(
    input: ValidRequest<StoreInstitutionApplication>,
) -> laravel::Result<Response> {
    let form = &*input;
    let code = form.institution_code.trim().to_ascii_uppercase();
    if code.is_empty() || code.len() < 2 {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "Institution code must be at least 2 characters.",
        ));
    }
    let name = form.institution_name.trim().to_string();
    if name.is_empty() {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "Institution name is required.",
        ));
    }
    let contact_name = form.contact_name.trim().to_string();
    let contact_email = form.contact_email.trim().to_ascii_lowercase();
    if contact_name.is_empty() || contact_email.is_empty() {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "A valid contact name and email are required.",
        ));
    }

    let slug = slugify(&code);
    if slug.is_empty() {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "Institution code must contain letters or numbers.",
        ));
    }

    if College::query()
        .filter(College::code.eq(code.clone()))
        .first()
        .await?
        .is_some()
    {
        return Ok(json_error(
            StatusCode::CONFLICT,
            "conflict",
            "An institution with this code already exists or has applied.",
        ));
    }
    if College::query()
        .filter(College::slug.eq(slug.clone()))
        .first()
        .await?
        .is_some()
    {
        return Ok(json_error(
            StatusCode::CONFLICT,
            "conflict",
            "An institution with this code already exists or has applied.",
        ));
    }

    let phone = form
        .contact_phone
        .as_ref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let city = form
        .city
        .as_ref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let country = form
        .country
        .as_ref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| Some("NG".into()));
    let website = form
        .website
        .as_ref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let notes = form
        .notes
        .as_ref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let submitted_at = laravel::now().to_string();
    let settings = json!({
        "exam_workflow": { "mode": "approval" },
        "institution_application": {
            "contact_name": contact_name,
            "contact_email": contact_email,
            "contact_phone": phone,
            "notes": notes,
            "submitted_at": submitted_at,
            "source": "public_landing",
        }
    });

    let college = create!(College {
        id: laravel::str::uuid7(),
        code,
        name,
        slug,
        status: "active".to_string(),
        short_name: None::<String>,
        email: Some(contact_email),
        phone,
        website,
        country,
        city,
        address: None::<String>,
        settings: Some(laravel::db::Json(settings)),
    })
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "data": {
                "college": college_summary(&college),
                "message": "Your college is registered and active. Staff can sign in once accounts are set up for this institution.",
            }
        })),
    )
        .into_response())
}

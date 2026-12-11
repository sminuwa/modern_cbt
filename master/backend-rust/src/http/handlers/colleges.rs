use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::models::{College, User};
use crate::support::api_error::json_error;
use crate::support::api_pagination;
use crate::support::centre_service;
use crate::support::tenant::college_header_matches;

#[laravel::query]
pub struct CollegeListQuery {
    pub q: Option<String>,
    pub status: Option<String>,
    pub per_page: Option<u32>,
    pub page: Option<u32>,
}

fn college_json(c: &College) -> serde_json::Value {
    json!({
        "id": c.id,
        "code": c.code,
        "name": c.name,
        "slug": c.slug,
        "status": c.status,
        "short_name": c.short_name,
        "email": c.email,
        "phone": c.phone,
        "website": c.website,
        "country": c.country,
        "city": c.city,
        "address": c.address,
    })
}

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

fn require_platform_admin(user: &User) -> Option<Response> {
    if user.is_platform_admin {
        None
    } else {
        Some(json_error(
            StatusCode::FORBIDDEN,
            "forbidden",
            "Only platform administrators can manage colleges.",
        ))
    }
}

pub async fn index(
    _user: Authenticated<User>,
    Query(filters): Query<CollegeListQuery>,
) -> laravel::Result<Json<serde_json::Value>> {
    let mut query = College::query().order_by(College::name);
    if let Some(status) = &filters.status {
        query = query.filter(College::status.eq(status.clone()));
    }
    if let Some(q) = filters.q.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let pattern = format!("%{q}%");
        query = query.filter(
            College::code.like(pattern.clone())
                | College::name.like(pattern.clone())
                | College::slug.like(pattern),
        );
    }
    let colleges = query.get().await?;

    let data: Vec<_> = colleges.iter().map(college_json).collect();

    let per_page = api_pagination::per_page(filters.per_page, 15, 100);
    let page = api_pagination::page(filters.page);
    let (page_data, meta) = api_pagination::paginate_vec(data, page, per_page);
    Ok(Json(api_pagination::envelope(json!(page_data), meta)))
}

pub async fn show(
    Authenticated(_user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }

    let Some(college) = College::find(college_id).await? else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "College not found",
        ));
    };

    let home_centre = centre_service::owned_home_centre_detail(college.id).await?;
    let centres = centre_service::centres_for_college(college.id).await?;
    let mut payload = college_json(&college);
    if let Some(obj) = payload.as_object_mut() {
        obj.insert("home_centre".into(), json!(home_centre));
        obj.insert("centres".into(), json!(centres));
    }

    Ok(Json(json!({ "data": payload })).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreCollege {
    #[validate(required, max_length(32))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    pub slug: Option<String>,
    pub short_name: Option<String>,
    pub status: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub website: Option<String>,
    pub country: Option<String>,
    pub city: Option<String>,
    pub address: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    form: ValidRequest<StoreCollege>,
) -> laravel::Result<Response> {
    if let Some(response) = require_platform_admin(&user) {
        return Ok(response);
    }

    let code = form.code.trim().to_ascii_uppercase();
    if code.is_empty() {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "College code is required.",
        ));
    }
    let name = form.name.trim().to_string();
    if name.is_empty() {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "College name is required.",
        ));
    }

    let slug_source = form
        .slug
        .as_ref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| code.clone());
    let slug = slugify(&slug_source);
    if slug.is_empty() {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "College slug is required.",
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
            "A college with this code already exists.",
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
            "A college with this slug already exists.",
        ));
    }

    let status = form
        .status
        .as_ref()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| matches!(s.as_str(), "active" | "inactive" | "pending"))
        .unwrap_or_else(|| "active".to_string());

    let college = create!(College {
        id: laravel::str::uuid7(),
        code,
        name,
        slug,
        status,
        short_name: form.short_name.clone().filter(|s| !s.trim().is_empty()),
        email: form.email.clone().filter(|s| !s.trim().is_empty()),
        phone: form.phone.clone().filter(|s| !s.trim().is_empty()),
        website: form.website.clone().filter(|s| !s.trim().is_empty()),
        country: form.country.clone().filter(|s| !s.trim().is_empty()),
        city: form.city.clone().filter(|s| !s.trim().is_empty()),
        address: form.address.clone().filter(|s| !s.trim().is_empty()),
        settings: Some(laravel::db::Json(json!({ "exam_workflow": { "mode": "approval" } }))),
    })
    .await?;

    // V1: one college ⇒ one owned centre + one runtime credential pair.
    let home = match centre_service::provision_home_centre_for_college(
        &user,
        college.id,
        &college.code,
        &college.name,
        college.city.clone(),
        college.country.clone(),
        college.address.clone(),
    )
    .await?
    {
        Ok(pair) => Some(pair),
        Err(message) => {
            return Ok(json_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "centre_provision_failed",
                format!("College was created, but exam venue provisioning failed: {message}"),
            ));
        }
    };

    let (centre, server) = home.unwrap();
    Ok((
        StatusCode::CREATED,
        Json(json!({
            "data": {
                "college": college_json(&college),
                "centre": centre,
                "server": server,
                "provisioning_note": "Exam venue and runtime credentials were created for this college. Store the client_secret now; it will not be shown again.",
            }
        })),
    )
        .into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateCollege {
    pub code: Option<String>,
    pub name: Option<String>,
    pub slug: Option<String>,
    pub short_name: Option<String>,
    pub status: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub website: Option<String>,
    pub country: Option<String>,
    pub city: Option<String>,
    pub address: Option<String>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<UpdateCollege>,
) -> laravel::Result<Response> {
    if let Some(response) = require_platform_admin(&user) {
        return Ok(response);
    }

    let Some(mut college) = College::find(college_id).await? else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "College not found",
        ));
    };

    let code = form
        .code
        .as_ref()
        .map(|s| s.trim().to_ascii_uppercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| college.code.clone());
    let name = form
        .name
        .as_ref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| college.name.clone());
    let slug = form
        .slug
        .as_ref()
        .map(|s| slugify(s))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| college.slug.clone());
    let status = form
        .status
        .as_ref()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| matches!(s.as_str(), "active" | "inactive" | "pending"))
        .unwrap_or_else(|| college.status.clone());

    if code != college.code
        && College::query()
            .filter(College::code.eq(code.clone()))
            .first()
            .await?
            .is_some()
    {
        return Ok(json_error(
            StatusCode::CONFLICT,
            "conflict",
            "A college with this code already exists.",
        ));
    }
    if slug != college.slug
        && College::query()
            .filter(College::slug.eq(slug.clone()))
            .first()
            .await?
            .is_some()
    {
        return Ok(json_error(
            StatusCode::CONFLICT,
            "conflict",
            "A college with this slug already exists.",
        ));
    }

    let short_name = if form.short_name.is_some() {
        form.short_name.clone().filter(|s| !s.trim().is_empty())
    } else {
        college.short_name.clone()
    };
    let email = if form.email.is_some() {
        form.email.clone().filter(|s| !s.trim().is_empty())
    } else {
        college.email.clone()
    };
    let phone = if form.phone.is_some() {
        form.phone.clone().filter(|s| !s.trim().is_empty())
    } else {
        college.phone.clone()
    };
    let website = if form.website.is_some() {
        form.website.clone().filter(|s| !s.trim().is_empty())
    } else {
        college.website.clone()
    };
    let country = if form.country.is_some() {
        form.country.clone().filter(|s| !s.trim().is_empty())
    } else {
        college.country.clone()
    };
    let city = if form.city.is_some() {
        form.city.clone().filter(|s| !s.trim().is_empty())
    } else {
        college.city.clone()
    };
    let address = if form.address.is_some() {
        form.address.clone().filter(|s| !s.trim().is_empty())
    } else {
        college.address.clone()
    };

    update!(college {
        code,
        name,
        slug,
        status,
        short_name,
        email,
        phone,
        website,
        country,
        city,
        address,
    })
    .await?;

    Ok(Json(json!({ "data": college_json(&college) })).into_response())
}

/// Platform admin: provision exam venue + runtime for colleges created before auto-provisioning.
pub async fn provision_exam_venue(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
) -> laravel::Result<Response> {
    if let Some(response) = require_platform_admin(&user) {
        return Ok(response);
    }

    let Some(college) = College::find(college_id).await? else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "College not found",
        ));
    };

    match centre_service::ensure_exam_venue_for_college(
        &user,
        college.id,
        &college.code,
        &college.name,
        college.city.clone(),
        college.country.clone(),
        college.address.clone(),
    )
    .await?
    {
        Ok((centre, server)) => Ok((
            StatusCode::CREATED,
            Json(json!({
                "data": {
                    "college": college_json(&college),
                    "centre": centre,
                    "server": server,
                    "provisioning_note": "Exam venue and runtime credentials are ready. Store the client_secret now; it will not be shown again.",
                }
            })),
        )
            .into_response()),
        Err(message) => Ok(json_error(StatusCode::CONFLICT, "conflict", message)),
    }
}

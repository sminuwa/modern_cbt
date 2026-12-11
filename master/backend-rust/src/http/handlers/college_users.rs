use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::models::{CollegeUser, CollegeUserRole, Role, User};
use crate::support::api_error::json_error;
use crate::support::api_pagination;
use crate::support::rbac;
use crate::support::tenant::college_header_matches;

#[laravel::query]
pub struct CollegeUserListQuery {
    pub per_page: Option<u32>,
    pub page: Option<u32>,
}

fn membership_json(m: &CollegeUser) -> serde_json::Value {
    let roles: Vec<_> = m
        .role_assignments
        .iter()
        .map(|a| {
            json!({
                "role_id": a.role.id,
                "slug": a.role.slug,
                "name": a.role.name,
                "department_id": a.department_id,
                "course_id": a.course_id,
            })
        })
        .collect();
    let u = &m.user;
    json!({
        "id": m.id,
        "college_id": m.college_id,
        "status": m.status,
        "staff_number": m.staff_number,
        "user": {
            "id": u.id,
            "uuid": u.uuid,
            "name": u.name,
            "email": u.email,
            "status": u.status,
            "is_platform_admin": u.is_platform_admin,
        },
        "roles": roles,
    })
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<CollegeUserListQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "users.manage").await? {
        return Ok(response);
    }

    let memberships = CollegeUser::query()
        .filter(CollegeUser::college_id.eq(college_id))
        .with((
            CollegeUser::user,
            CollegeUser::role_assignments.with(CollegeUserRole::role),
        ))
        .order_by(CollegeUser::created_at)
        .get()
        .await?;

    // Platform admins may hold a membership for tooling, but they are not college staff.
    let data: Vec<_> = memberships
        .into_iter()
        .filter(|m| !m.user.is_platform_admin)
        .map(|m| membership_json(&m))
        .collect();

    let per_page = api_pagination::per_page(filters.per_page, 15, 100);
    let page = api_pagination::page(filters.page);
    let (page_data, meta) = api_pagination::paginate_vec(data, page, per_page);
    Ok(Json(api_pagination::envelope(json!(page_data), meta)).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreCollegeUser {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255))]
    pub email: String,
    pub password: Option<String>,
    pub staff_number: Option<String>,
    #[validate(required, max_length(64))]
    pub role_slug: String,
    pub scope: Option<String>,
    pub department_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<StoreCollegeUser>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "users.manage").await? {
        return Ok(response);
    }

    let email = form.email.trim().to_ascii_lowercase();
    let name = form.name.trim().to_string();
    if email.is_empty() || name.is_empty() {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "Name and email are required.",
        ));
    }

    let role_slug = form.role_slug.trim().to_ascii_lowercase();
    let roles = Role::query()
        .filter(Role::slug.eq(role_slug.clone()))
        .get()
        .await?;
    let Some(role) = roles.into_iter().find(|r| {
        r.college_id.is_none() || r.college_id == Some(college_id)
    }) else {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "Role not found for this college.",
        ));
    };

    let scope = form
        .scope
        .as_ref()
        .map(|s| s.trim().to_ascii_lowercase())
        .unwrap_or_else(|| "college".to_string());
    let (department_id, course_id) = match scope.as_str() {
        "course" => {
            if form.course_id.is_none() {
                return Ok(json_error(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "validation_failed",
                    "Course scope requires course_id.",
                ));
            }
            (form.department_id, form.course_id)
        }
        "department" => {
            if form.department_id.is_none() {
                return Ok(json_error(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "validation_failed",
                    "Department scope requires department_id.",
                ));
            }
            (form.department_id, None)
        }
        _ => (None, None),
    };

    let staff_user = if let Some(existing) = User::query()
        .filter(User::email.eq(email.clone()))
        .first()
        .await?
    {
        if existing.is_platform_admin {
            return Ok(json_error(
                StatusCode::CONFLICT,
                "conflict",
                "Platform administrators cannot be added as college staff.",
            ));
        }
        existing
    } else {
        let password = form
            .password
            .as_ref()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "password".to_string());
        if password.len() < 8 {
            return Ok(json_error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation_failed",
                "Password must be at least 8 characters.",
            ));
        }
        create!(User::factory() {
            uuid: laravel::str::uuid7(),
            name: name.clone(),
            email: email.clone(),
            password: password,
            is_platform_admin: false,
            status: "active",
        })
        .await?
    };

    let membership = if let Some(existing) = CollegeUser::query()
        .filter(CollegeUser::college_id.eq(college_id))
        .filter(CollegeUser::user_id.eq(staff_user.id))
        .first()
        .await?
    {
        existing
    } else {
        create!(CollegeUser {
            id: laravel::str::uuid7(),
            college_id,
            user_id: staff_user.id,
            status: "active".to_string(),
            staff_number: form
                .staff_number
                .clone()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
        })
        .await?
    };

    let already = CollegeUserRole::query()
        .filter(CollegeUserRole::college_user_id.eq(membership.id))
        .filter(CollegeUserRole::role_id.eq(role.id))
        .filter(CollegeUserRole::department_id.eq(department_id))
        .filter(CollegeUserRole::course_id.eq(course_id))
        .first()
        .await?;
    if already.is_none() {
        create!(CollegeUserRole {
            id: laravel::str::uuid7(),
            college_user_id: membership.id,
            role_id: role.id,
            department_id,
            course_id,
        })
        .await?;
    }

    let Some(loaded) = CollegeUser::query()
        .filter(CollegeUser::id.eq(membership.id))
        .with((
            CollegeUser::user,
            CollegeUser::role_assignments.with(CollegeUserRole::role),
        ))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "server_error",
            "Created membership could not be reloaded.",
        ));
    };

    Ok((
        StatusCode::CREATED,
        Json(json!({ "data": membership_json(&loaded) })),
    )
        .into_response())
}

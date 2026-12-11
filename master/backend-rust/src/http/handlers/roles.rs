use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::models::{
    CollegeUser, CollegeUserRole, Course, Department, Permission, Role, User,
};
use crate::support::api_error::json_error;
use crate::support::api_pagination;
use crate::support::rbac;
use crate::support::tenant::college_header_matches;

#[laravel::query]
pub struct RoleListQuery {
    pub per_page: Option<u32>,
    pub page: Option<u32>,
}

#[laravel::query]
pub struct AssignmentListQuery {
    pub q: Option<String>,
    pub scope: Option<String>,
    pub per_page: Option<u32>,
    pub page: Option<u32>,
}

fn role_json(role: &Role) -> serde_json::Value {
    let permissions: Vec<_> = role
        .permissions
        .iter()
        .map(|p| json!({ "id": p.id, "slug": p.slug, "name": p.name }))
        .collect();
    json!({
        "id": role.id,
        "college_id": role.college_id,
        "name": role.name,
        "slug": role.slug,
        "is_system": role.is_system,
        "permissions": permissions,
    })
}

fn slugify(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in raw.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "role".to_string()
    } else {
        out
    }
}

async fn resolve_permission_ids(slugs: &[String]) -> laravel::Result<Result<Vec<Uuid>, Response>> {
    let mut ids = Vec::new();
    let mut missing = Vec::new();
    for slug in slugs {
        let normalized = slug.trim().to_ascii_lowercase();
        if normalized.is_empty() {
            continue;
        }
        match Permission::query()
            .filter(Permission::slug.eq(normalized.clone()))
            .first()
            .await?
        {
            Some(perm) => {
                if !ids.contains(&perm.id) {
                    ids.push(perm.id);
                }
            }
            None => missing.push(normalized),
        }
    }
    if !missing.is_empty() {
        return Ok(Err(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            format!("Unknown permission slug(s): {}", missing.join(", ")),
        )));
    }
    if ids.is_empty() {
        return Ok(Err(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "At least one permission is required.",
        )));
    }
    Ok(Ok(ids))
}

async fn load_role(role_id: Uuid) -> laravel::Result<Option<Role>> {
    Role::query()
        .filter(Role::id.eq(role_id))
        .with(Role::permissions)
        .first()
        .await
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<RoleListQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
        return Ok(response);
    }

    let roles = Role::query()
        .filter(Role::college_id.is_null() | Role::college_id.eq(college_id))
        .with(Role::permissions)
        .order_by(Role::name)
        .get()
        .await?;

    let data: Vec<_> = roles.iter().map(role_json).collect();
    let per_page = api_pagination::per_page(filters.per_page, 15, 100);
    let page = api_pagination::page(filters.page);
    let (page_data, meta) = api_pagination::paginate_vec(data, page, per_page);
    Ok(Json(api_pagination::envelope(json!(page_data), meta)).into_response())
}

pub async fn permissions_catalog(
    Authenticated(_user): Authenticated<User>,
) -> laravel::Result<Json<serde_json::Value>> {
    let perms = Permission::query()
        .order_by(Permission::slug)
        .get()
        .await?;
    let data: Vec<_> = perms
        .into_iter()
        .map(|p| {
            json!({
                "id": p.id,
                "slug": p.slug,
                "name": p.name,
                "group": p.group,
            })
        })
        .collect();
    Ok(Json(json!({ "data": data })))
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreRole {
    #[validate(required, max_length(120))]
    pub name: String,
    pub slug: Option<String>,
    #[validate(required)]
    pub permissions: Vec<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    form: ValidRequest<StoreRole>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "users.manage").await? {
        return Ok(response);
    }

    let name = form.name.trim().to_string();
    if name.is_empty() {
        return Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "Role name is required.",
        ));
    }

    let slug = form
        .slug
        .as_ref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(slugify)
        .unwrap_or_else(|| slugify(&name));

    let clash = Role::query()
        .filter(Role::slug.eq(slug.clone()))
        .filter(Role::college_id.is_null() | Role::college_id.eq(college_id))
        .first()
        .await?;
    if clash.is_some() {
        return Ok(json_error(
            StatusCode::CONFLICT,
            "conflict",
            "A role with this slug already exists for this college.",
        ));
    }

    let permission_ids = match resolve_permission_ids(&form.permissions).await? {
        Ok(ids) => ids,
        Err(response) => return Ok(response),
    };

    let role = create!(Role {
        id: laravel::str::uuid7(),
        college_id: Some(college_id),
        name: name.clone(),
        slug: slug.clone(),
        is_system: false,
    })
    .await?;

    role.permissions().sync(permission_ids).await?;

    let Some(loaded) = load_role(role.id).await? else {
        return Ok(json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "server_error",
            "Created role could not be reloaded.",
        ));
    };

    Ok((
        StatusCode::CREATED,
        Json(json!({ "data": role_json(&loaded) })),
    )
        .into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateRole {
    pub name: Option<String>,
    pub permissions: Option<Vec<String>>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((college_id, role_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<UpdateRole>,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(form.request(), &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_permission(&user, college_id, "users.manage").await? {
        return Ok(response);
    }

    let Some(mut role) = Role::query()
        .filter(Role::id.eq(role_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Role not found.",
        ));
    };

    if role.is_system || role.college_id != Some(college_id) {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "forbidden",
            "System roles are fixed. Create a college role to customise permissions.",
        ));
    }

    if let Some(name) = form.name.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        update!(role { name: name.to_string() }).await?;
    }

    if let Some(permissions) = &form.permissions {
        let permission_ids = match resolve_permission_ids(permissions).await? {
            Ok(ids) => ids,
            Err(response) => return Ok(response),
        };
        role.permissions().sync(permission_ids).await?;
    }

    let Some(loaded) = load_role(role_id).await? else {
        return Ok(json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "server_error",
            "Updated role could not be reloaded.",
        ));
    };

    Ok(Json(json!({ "data": role_json(&loaded) })).into_response())
}

pub async fn assignments(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    Query(filters): Query<AssignmentListQuery>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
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

    let mut rows = Vec::new();
    for membership in memberships {
        if membership.user.is_platform_admin {
            continue;
        }
        for assignment in membership.role_assignments.iter() {
            let scope = if assignment.course_id.is_some() {
                "course"
            } else if assignment.department_id.is_some() {
                "department"
            } else {
                "college"
            };

            let department = if let Some(department_id) = assignment.department_id {
                Department::query()
                    .filter(Department::id.eq(department_id))
                    .filter(Department::college_id.eq(college_id))
                    .first()
                    .await?
                    .map(|d| json!({ "id": d.id, "code": d.code, "name": d.name }))
            } else {
                None
            };

            let course = if let Some(course_id) = assignment.course_id {
                Course::query()
                    .filter(Course::id.eq(course_id))
                    .filter(Course::college_id.eq(college_id))
                    .first()
                    .await?
                    .map(|c| json!({ "id": c.id, "code": c.code, "name": c.name }))
            } else {
                None
            };

            rows.push(json!({
                "id": assignment.id,
                "scope": scope,
                "role": assignment.role.slug,
                "role_name": assignment.role.name,
                "role_id": assignment.role_id,
                "department_id": assignment.department_id,
                "course_id": assignment.course_id,
                "department": department,
                "course": course,
                "user": {
                    "id": membership.user.id,
                    "name": membership.user.name,
                    "email": membership.user.email,
                    "status": membership.user.status,
                },
                "membership_id": membership.id,
                "staff_number": membership.staff_number,
            }));
        }
    }

    if let Some(scope) = filters
        .scope
        .as_ref()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
    {
        rows.retain(|row| row.get("scope").and_then(|v| v.as_str()) == Some(scope.as_str()));
    }

    if let Some(q) = filters.q.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let needle = q.to_ascii_lowercase();
        rows.retain(|row| {
            let user = row.get("user");
            let hay = format!(
                "{} {} {} {}",
                user.and_then(|u| u.get("name")).and_then(|v| v.as_str()).unwrap_or(""),
                user.and_then(|u| u.get("email")).and_then(|v| v.as_str()).unwrap_or(""),
                row.get("role_name").and_then(|v| v.as_str()).unwrap_or(""),
                row.get("role").and_then(|v| v.as_str()).unwrap_or(""),
            )
            .to_ascii_lowercase();
            hay.contains(&needle)
        });
    }

    let per_page = api_pagination::per_page(filters.per_page, 15, 100);
    let page = api_pagination::page(filters.page);
    let (page_data, meta) = api_pagination::paginate_vec(rows, page, per_page);
    Ok(Json(api_pagination::envelope(json!(page_data), meta)).into_response())
}

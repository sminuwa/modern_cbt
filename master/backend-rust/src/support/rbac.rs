use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{CollegeUser, CollegeUserRole, Permission, Role, User};
use crate::support::api_error::json_error;

pub async fn membership_for(user: &User, college_id: Uuid) -> laravel::Result<Option<CollegeUser>> {
    Ok(CollegeUser::query()
        .filter(
            CollegeUser::user_id.eq(user.id)
                & CollegeUser::college_id.eq(college_id)
                & CollegeUser::status.eq("active"),
        )
        .first()
        .await?)
}

pub async fn permission_slugs_for_college(
    user: &User,
    college_id: Uuid,
) -> laravel::Result<Vec<String>> {
    if user.is_platform_admin {
        let all = Permission::query().order_by(Permission::slug).get().await?;
        return Ok(all.into_iter().map(|p| p.slug).collect());
    }

    let Some(membership) = membership_for(user, college_id).await? else {
        return Ok(Vec::new());
    };

    let assignments = CollegeUserRole::query()
        .filter(CollegeUserRole::college_user_id.eq(membership.id))
        .with(CollegeUserRole::role.with(Role::permissions))
        .get()
        .await?;

    let mut slugs = Vec::new();
    for assignment in assignments {
        for permission in &*assignment.role.permissions {
            if !slugs.iter().any(|s| s == &permission.slug) {
                slugs.push(permission.slug.clone());
            }
        }
    }
    slugs.sort();
    Ok(slugs)
}

pub async fn has_permission_in_college(
    user: &User,
    college_id: Uuid,
    permission: &str,
) -> laravel::Result<bool> {
    if user.is_platform_admin {
        return Ok(true);
    }
    Ok(permission_slugs_for_college(user, college_id)
        .await?
        .iter()
        .any(|s| s == permission))
}

pub async fn require_college_access(
    user: &User,
    college_id: Uuid,
) -> laravel::Result<Result<(), Response>> {
    if user.is_platform_admin {
        return Ok(Ok(()));
    }
    if membership_for(user, college_id).await?.is_some() {
        return Ok(Ok(()));
    }
    Ok(Err(json_error(
        StatusCode::FORBIDDEN,
        "forbidden",
        "You cannot access this college.",
    )))
}

pub async fn require_permission(
    user: &User,
    college_id: Uuid,
    permission: &str,
) -> laravel::Result<Result<(), Response>> {
    if has_permission_in_college(user, college_id, permission).await? {
        return Ok(Ok(()));
    }
    Ok(Err(json_error(
        StatusCode::FORBIDDEN,
        "forbidden",
        &format!("Missing permission: {permission}"),
    )))
}

pub async fn me_colleges_payload(user: &User) -> laravel::Result<Vec<Value>> {
    let memberships = CollegeUser::query()
        .filter(CollegeUser::user_id.eq(user.id))
        .with((
            CollegeUser::college,
            CollegeUser::role_assignments.with(CollegeUserRole::role),
        ))
        .get()
        .await?;

    let mut out = Vec::new();
    for membership in memberships {
        let college = &membership.college;
        let roles: Vec<String> = membership
            .role_assignments
            .iter()
            .map(|a| a.role.slug.clone())
            .collect();
        let permissions = permission_slugs_for_college(user, college.id).await?;
        out.push(json!({
            "college_id": college.id,
            "college_name": college.name,
            "status": membership.status,
            "roles": roles,
            "permissions": permissions,
        }));
    }
    Ok(out)
}

use laravel::auth::Authenticated;
use laravel::hash;
use laravel::http::Request;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::models::{CentreServer, ExaminationCentre, User};
use crate::support::api_error::json_error;
use crate::support::api_pagination;
use crate::support::centre_presenter;
use crate::support::centre_service;
use crate::support::rbac;
use crate::support::tenant::college_header_matches;

#[laravel::query]
pub struct CentreListQuery {
    pub q: Option<String>,
    pub r#type: Option<String>,
    pub status: Option<String>,
    pub per_page: Option<u32>,
    pub page: Option<u32>,
}

#[laravel::query]
pub struct ServerListQuery {
    pub q: Option<String>,
    pub status: Option<String>,
    pub centre_id: Option<Uuid>,
    pub per_page: Option<u32>,
    pub page: Option<u32>,
}

async fn can_manage_centres(user: &User, owner_college_id: Option<Uuid>) -> laravel::Result<bool> {
    if user.is_platform_admin {
        return Ok(true);
    }
    if let Some(college_id) = owner_college_id {
        return rbac::has_permission_in_college(user, college_id, "centres.manage").await;
    }
    // commercial / platform: any membership with centres.manage
    let colleges = rbac::me_colleges_payload(user).await?;
    Ok(colleges.iter().any(|c| {
        c.get("permissions")
            .and_then(|p| p.as_array())
            .map(|arr| arr.iter().any(|s| s == "centres.manage"))
            .unwrap_or(false)
    }))
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<CentreListQuery>,
) -> laravel::Result<Response> {
    if !can_manage_centres(&user, None).await? {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "forbidden",
            "Missing permission: centres.manage",
        ));
    }

    let mut query = ExaminationCentre::query().order_by(ExaminationCentre::code);
    if let Some(t) = &filters.r#type {
        query = query.filter(ExaminationCentre::centre_type.eq(t.clone()));
    }
    if let Some(status) = &filters.status {
        query = query.filter(ExaminationCentre::status.eq(status.clone()));
    }
    if let Some(q) = filters.q.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let pattern = format!("%{q}%");
        query = query.filter(
            ExaminationCentre::code.like(pattern.clone())
                | ExaminationCentre::name.like(pattern.clone())
                | ExaminationCentre::city.like(pattern.clone())
                | ExaminationCentre::country.like(pattern.clone())
                | ExaminationCentre::centre_type.like(pattern.clone())
                | ExaminationCentre::status.like(pattern),
        );
    }

    let centres = query.get().await?;
    let mut data = Vec::new();
    for centre in centres {
        let servers = CentreServer::query()
            .filter(CentreServer::centre_id.eq(centre.id))
            .get()
            .await?
            .len();
        let auths = crate::models::CentreCollegeAuthorization::query()
            .filter(crate::models::CentreCollegeAuthorization::centre_id.eq(centre.id))
            .get()
            .await?
            .len();
        data.push(centre_presenter::summary(&centre, servers, auths));
    }

    let per_page = api_pagination::per_page(filters.per_page, 25, 100);
    let page = api_pagination::page(filters.page);
    let (page_data, meta) = api_pagination::paginate_vec(data, page, per_page);
    Ok(Json(api_pagination::envelope(json!(page_data), meta)).into_response())
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(centre_id): Params<Uuid>,
) -> laravel::Result<Response> {
    let Some(centre) = ExaminationCentre::query()
        .filter(ExaminationCentre::id.eq(centre_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Centre not found.",
        ));
    };
    if !can_manage_centres(&user, centre.owner_college_id).await? && !user.is_platform_admin {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "forbidden",
            "Missing permission: centres.manage",
        ));
    }
    Ok(Json(json!({ "data": centre_service::load_detail(centre.id).await? })).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreCentre {
    #[validate(required, max_length(64))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    pub r#type: Option<String>,
    pub owner_college_id: Option<Uuid>,
    pub capacity: Option<i32>,
    pub city: Option<String>,
    pub country: Option<String>,
    pub address: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    form: ValidRequest<StoreCentre>,
) -> laravel::Result<Response> {
    let centre_type = form
        .r#type
        .clone()
        .unwrap_or_else(|| "college_owned".to_string());
    if !can_manage_centres(&user, form.owner_college_id).await? {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "forbidden",
            "Missing permission: centres.manage",
        ));
    }
    match centre_service::create_centre(
        &user,
        form.code.clone(),
        form.name.clone(),
        centre_type,
        form.owner_college_id,
        form.capacity.unwrap_or(0),
        form.city.clone(),
        form.country.clone(),
        form.address.clone(),
    )
    .await?
    {
        Ok(data) => Ok((StatusCode::CREATED, Json(json!({ "data": data }))).into_response()),
        Err(message) => Ok(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            message,
        )),
    }
}

pub async fn approve(
    Authenticated(user): Authenticated<User>,
    Params(centre_id): Params<Uuid>,
) -> laravel::Result<Response> {
    let Some(centre) = ExaminationCentre::find(centre_id).await? else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Centre not found.",
        ));
    };
    if !can_manage_centres(&user, centre.owner_college_id).await? {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "forbidden",
            "Missing permission: centres.manage",
        ));
    }
    match centre_service::approve(centre, &user).await? {
        Ok(data) => Ok(Json(json!({ "data": data })).into_response()),
        Err(message) => Ok(json_error(StatusCode::CONFLICT, "conflict", message)),
    }
}

pub async fn activate(
    Authenticated(user): Authenticated<User>,
    Params(centre_id): Params<Uuid>,
) -> laravel::Result<Response> {
    let Some(centre) = ExaminationCentre::find(centre_id).await? else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Centre not found.",
        ));
    };
    if !can_manage_centres(&user, centre.owner_college_id).await? {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "forbidden",
            "Missing permission: centres.manage",
        ));
    }
    match centre_service::activate(centre, &user).await? {
        Ok(data) => Ok(Json(json!({ "data": data })).into_response()),
        Err(message) => Ok(json_error(StatusCode::CONFLICT, "conflict", message)),
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct SuspendCentre {
    pub notes: Option<String>,
}

pub async fn suspend(
    Authenticated(user): Authenticated<User>,
    Params(centre_id): Params<Uuid>,
    form: ValidRequest<SuspendCentre>,
) -> laravel::Result<Response> {
    let Some(centre) = ExaminationCentre::find(centre_id).await? else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Centre not found.",
        ));
    };
    if !can_manage_centres(&user, centre.owner_college_id).await? {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "forbidden",
            "Missing permission: centres.manage",
        ));
    }
    match centre_service::suspend(centre, &user, form.notes.clone()).await? {
        Ok(data) => Ok(Json(json!({ "data": data })).into_response()),
        Err(message) => Ok(json_error(StatusCode::CONFLICT, "conflict", message)),
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct AuthorizeCollege {
    #[validate(required)]
    pub college_id: Uuid,
    pub notes: Option<String>,
}

pub async fn authorize_college(
    Authenticated(user): Authenticated<User>,
    Params(centre_id): Params<Uuid>,
    form: ValidRequest<AuthorizeCollege>,
) -> laravel::Result<Response> {
    let Some(centre) = ExaminationCentre::find(centre_id).await? else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Centre not found.",
        ));
    };
    if !can_manage_centres(&user, centre.owner_college_id).await? {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "forbidden",
            "Missing permission: centres.manage",
        ));
    }
    match centre_service::authorize_college(
        &centre,
        form.college_id,
        &user,
        form.notes.clone(),
    )
    .await?
    {
        Ok(data) => Ok(Json(json!({ "data": data })).into_response()),
        Err(message) => Ok(json_error(StatusCode::CONFLICT, "conflict", message)),
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct RegisterServer {
    #[validate(required, max_length(64))]
    pub server_code: String,
    pub hostname: Option<String>,
    pub software_version: Option<String>,
}

pub async fn register_server(
    Authenticated(user): Authenticated<User>,
    Params(centre_id): Params<Uuid>,
    form: ValidRequest<RegisterServer>,
) -> laravel::Result<Response> {
    let Some(centre) = ExaminationCentre::find(centre_id).await? else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Centre not found.",
        ));
    };
    if !can_manage_centres(&user, centre.owner_college_id).await? {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "forbidden",
            "Missing permission: centres.manage",
        ));
    }
    match centre_service::register_server(
        &centre,
        &user,
        form.server_code.clone(),
        form.hostname.clone(),
        form.software_version.clone(),
    )
    .await?
    {
        Ok((server, plain)) => Ok((
            StatusCode::CREATED,
            Json(json!({ "data": centre_presenter::server(&server, Some(&plain)) })),
        )
            .into_response()),
        Err(message) => Ok(json_error(StatusCode::CONFLICT, "conflict", message)),
    }
}

pub async fn activate_server(
    Authenticated(user): Authenticated<User>,
    Params((centre_id, server_id)): Params<(Uuid, Uuid)>,
) -> laravel::Result<Response> {
    let Some(centre) = ExaminationCentre::find(centre_id).await? else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Centre not found.",
        ));
    };
    if !can_manage_centres(&user, centre.owner_college_id).await? {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "forbidden",
            "Missing permission: centres.manage",
        ));
    }
    let Some(server) = CentreServer::query()
        .filter(CentreServer::id.eq(server_id))
        .filter(CentreServer::centre_id.eq(centre_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Server not found.",
        ));
    };
    match centre_service::activate_server(server, &user).await? {
        Ok(server) => Ok(Json(json!({ "data": centre_presenter::server(&server, None) })).into_response()),
        Err(message) => Ok(json_error(StatusCode::CONFLICT, "conflict", message)),
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct RevokeServer {
    pub notes: Option<String>,
}

pub async fn revoke_server(
    Authenticated(user): Authenticated<User>,
    Params((centre_id, server_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<RevokeServer>,
) -> laravel::Result<Response> {
    let Some(centre) = ExaminationCentre::find(centre_id).await? else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Centre not found.",
        ));
    };
    if !can_manage_centres(&user, centre.owner_college_id).await? {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "forbidden",
            "Missing permission: centres.manage",
        ));
    }
    let Some(server) = CentreServer::query()
        .filter(CentreServer::id.eq(server_id))
        .filter(CentreServer::centre_id.eq(centre_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Server not found.",
        ));
    };
    let server = centre_service::revoke_server(server, &user, form.notes.clone()).await?;
    Ok(Json(json!({ "data": centre_presenter::server(&server, None) })).into_response())
}

#[laravel::input]
#[validate(anyone)]
pub struct Heartbeat {
    #[validate(required)]
    pub client_id: String,
    #[validate(required)]
    pub client_secret: String,
    pub sync_status: Option<String>,
    pub software_version: Option<String>,
    pub hostname: Option<String>,
}

pub async fn heartbeat(
    Authenticated(_user): Authenticated<User>,
    Params((centre_id, server_id)): Params<(Uuid, Uuid)>,
    form: ValidRequest<Heartbeat>,
) -> laravel::Result<Response> {
    let Some(server) = CentreServer::query()
        .filter(CentreServer::id.eq(server_id))
        .filter(CentreServer::centre_id.eq(centre_id))
        .first()
        .await?
    else {
        return Ok(json_error(
            StatusCode::NOT_FOUND,
            "not_found",
            "Server not found.",
        ));
    };
    if server.client_id != form.client_id
        || !hash::check(&form.client_secret, &server.client_secret_hash).await
    {
        return Ok(json_error(
            StatusCode::UNAUTHORIZED,
            "invalid_credentials",
            "Invalid centre server credentials.",
        ));
    }
    match centre_service::heartbeat(
        server,
        form.sync_status.clone(),
        form.software_version.clone(),
        form.hostname.clone(),
    )
    .await?
    {
        Ok(server) => Ok(Json(json!({ "data": centre_presenter::server(&server, None) })).into_response()),
        Err(message) => Ok(json_error(StatusCode::CONFLICT, "conflict", message)),
    }
}

pub async fn for_college(
    Authenticated(user): Authenticated<User>,
    Params(college_id): Params<Uuid>,
    request: Request,
) -> laravel::Result<Response> {
    if let Err(response) = college_header_matches(&request, &college_id) {
        return Ok(response);
    }
    if let Err(response) = rbac::require_college_access(&user, college_id).await? {
        return Ok(response);
    }
    let data = centre_service::centres_for_college(college_id).await?;
    Ok(Json(json!({ "data": data })).into_response())
}

pub async fn servers_index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ServerListQuery>,
) -> laravel::Result<Response> {
    if !can_manage_centres(&user, None).await? {
        return Ok(json_error(
            StatusCode::FORBIDDEN,
            "forbidden",
            "Missing permission: centres.manage",
        ));
    }

    let mut query = CentreServer::query().order_by(CentreServer::server_code);
    if let Some(status) = &filters.status {
        query = query.filter(CentreServer::status.eq(status.clone()));
    }
    if let Some(centre_id) = filters.centre_id {
        query = query.filter(CentreServer::centre_id.eq(centre_id));
    }
    if let Some(q) = filters.q.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let pattern = format!("%{q}%");
        query = query.filter(
            CentreServer::server_code.like(pattern.clone())
                | CentreServer::hostname.like(pattern.clone())
                | CentreServer::client_id.like(pattern),
        );
    }

    let servers = query.get().await?;
    let mut data = Vec::new();
    for server in servers {
        let Some(centre) = ExaminationCentre::find(server.centre_id).await? else {
            continue;
        };
        if !can_manage_centres(&user, centre.owner_college_id).await? && !user.is_platform_admin {
            continue;
        }
        data.push(centre_presenter::server_row(&server, &centre));
    }

    let per_page = api_pagination::per_page(filters.per_page, 25, 100);
    let page = api_pagination::page(filters.page);
    let (page_data, meta) = api_pagination::paginate_vec(data, page, per_page);
    Ok(Json(api_pagination::envelope(json!(page_data), meta)).into_response())
}

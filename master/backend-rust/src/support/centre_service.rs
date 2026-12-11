use laravel::db::Json;
use laravel::hash::{self, PasswordHash};
use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{
    CentreCollegeAuthorization, CentreServer, CentreStatusEvent, ExaminationCentre, User,
};
use crate::support::centre_presenter;

pub async fn load_detail(centre_id: Uuid) -> laravel::Result<Value> {
    let centre = ExaminationCentre::query()
        .filter(ExaminationCentre::id.eq(centre_id))
        .first()
        .await?
        .expect("centre");
    let authorizations = CentreCollegeAuthorization::query()
        .filter(CentreCollegeAuthorization::centre_id.eq(centre_id))
        .with(CentreCollegeAuthorization::college)
        .get()
        .await?;
    let servers = CentreServer::query()
        .filter(CentreServer::centre_id.eq(centre_id))
        .order_by(CentreServer::server_code)
        .get()
        .await?;
    Ok(centre_presenter::detail(&centre, &authorizations, &servers))
}

/// V1 default: one college-owned centre + one active server credential pair.
/// Returns `(centre_detail, server_json_with_one_time_secret)`.
pub async fn provision_home_centre_for_college(
    actor: &User,
    college_id: Uuid,
    college_code: &str,
    college_name: &str,
    city: Option<String>,
    country: Option<String>,
    address: Option<String>,
) -> laravel::Result<Result<(Value, Value), String>> {
    let centre_code = format!("{college_code}-CTR");
    let centre_name = format!("{college_name} Exam Venue");

    let created = match create_centre(
        actor,
        centre_code,
        centre_name,
        "college_owned".to_string(),
        Some(college_id),
        0,
        city,
        country,
        address,
    )
    .await?
    {
        Ok(data) => data,
        Err(message) => return Ok(Err(message.to_string())),
    };

    let centre_id = created
        .get("id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok());
    let Some(centre_id) = centre_id else {
        return Ok(Err("Exam venue was created without an id.".into()));
    };

    let Some(centre) = ExaminationCentre::query()
        .filter(ExaminationCentre::id.eq(centre_id))
        .first()
        .await?
    else {
        return Ok(Err("Exam venue could not be reloaded.".into()));
    };

    let centre = match approve(centre, actor).await? {
        Ok(_) => ExaminationCentre::query()
            .filter(ExaminationCentre::id.eq(centre_id))
            .first()
            .await?
            .expect("centre after approve"),
        Err(message) => return Ok(Err(message.to_string())),
    };

    let centre = match activate(centre, actor).await? {
        Ok(_) => ExaminationCentre::query()
            .filter(ExaminationCentre::id.eq(centre_id))
            .first()
            .await?
            .expect("centre after activate"),
        Err(message) => return Ok(Err(message.to_string())),
    };

    let (server, plain_secret) = match register_server(
        &centre,
        actor,
        format!("{college_code}-SRV-01"),
        Some(format!("{college_code}-primary").to_ascii_lowercase()),
        None,
    )
    .await?
    {
        Ok(pair) => pair,
        Err(message) => return Ok(Err(message.to_string())),
    };

    let server = match activate_server(server, actor).await? {
        Ok(server) => server,
        Err(message) => return Ok(Err(message.to_string())),
    };

    Ok(Ok((
        load_detail(centre_id).await?,
        centre_presenter::server(&server, Some(&plain_secret)),
    )))
}

/// Backfill exam venue + runtime for colleges registered before auto-provisioning.
/// - No venue → full provision (venue + server + one-time secret)
/// - Venue but no usable server → register/activate a primary server + one-time secret
/// - Venue + usable server already present → error
pub async fn ensure_exam_venue_for_college(
    actor: &User,
    college_id: Uuid,
    college_code: &str,
    college_name: &str,
    city: Option<String>,
    country: Option<String>,
    address: Option<String>,
) -> laravel::Result<Result<(Value, Value), String>> {
    let existing = ExaminationCentre::query()
        .filter(ExaminationCentre::owner_college_id.eq(college_id))
        .filter(ExaminationCentre::centre_type.eq("college_owned".to_string()))
        .order_by(ExaminationCentre::code)
        .first()
        .await?;

    let Some(mut centre) = existing else {
        return provision_home_centre_for_college(
            actor,
            college_id,
            college_code,
            college_name,
            city,
            country,
            address,
        )
        .await;
    };

    if centre.status == "pending" {
        let centre_id = centre.id;
        match approve(centre, actor).await? {
            Ok(_) => {
                centre = ExaminationCentre::query()
                    .filter(ExaminationCentre::id.eq(centre_id))
                    .first()
                    .await?
                    .expect("centre after approve");
            }
            Err(message) => return Ok(Err(message.to_string())),
        }
    }
    if centre.status == "approved" {
        let centre_id = centre.id;
        match activate(centre, actor).await? {
            Ok(_) => {
                centre = ExaminationCentre::query()
                    .filter(ExaminationCentre::id.eq(centre_id))
                    .first()
                    .await?
                    .expect("centre after activate");
            }
            Err(message) => return Ok(Err(message.to_string())),
        }
    }

    let servers = CentreServer::query()
        .filter(CentreServer::centre_id.eq(centre.id))
        .get()
        .await?;
    let has_usable = servers.iter().any(|s| s.status != "revoked");
    if has_usable {
        return Ok(Err(
            "This college already has an exam venue and a runtime server.".into(),
        ));
    }

    let next_index = servers.len() + 1;
    let (server, plain_secret) = match register_server(
        &centre,
        actor,
        format!("{college_code}-SRV-{next_index:02}"),
        Some(format!("{college_code}-primary").to_ascii_lowercase()),
        None,
    )
    .await?
    {
        Ok(pair) => pair,
        Err(message) => return Ok(Err(message.to_string())),
    };

    let server = match activate_server(server, actor).await? {
        Ok(server) => server,
        Err(message) => return Ok(Err(message.to_string())),
    };

    Ok(Ok((
        load_detail(centre.id).await?,
        centre_presenter::server(&server, Some(&plain_secret)),
    )))
}

/// Owned home centre with servers (any status) for college detail pages.
pub async fn owned_home_centre_detail(college_id: Uuid) -> laravel::Result<Option<Value>> {
    let centre = ExaminationCentre::query()
        .filter(ExaminationCentre::owner_college_id.eq(college_id))
        .filter(ExaminationCentre::centre_type.eq("college_owned".to_string()))
        .order_by(ExaminationCentre::code)
        .first()
        .await?;
    match centre {
        Some(c) => Ok(Some(load_detail(c.id).await?)),
        None => Ok(None),
    }
}

/// V1 assignment payload for a college's owned home centre (approved/active).
pub async fn home_centre_assignment(college_id: Uuid) -> laravel::Result<Option<Value>> {
    let centre = ExaminationCentre::query()
        .filter(ExaminationCentre::owner_college_id.eq(college_id))
        .filter(ExaminationCentre::centre_type.eq("college_owned".to_string()))
        .filter(
            ExaminationCentre::status.eq("approved".to_string())
                | ExaminationCentre::status.eq("active".to_string()),
        )
        .order_by(ExaminationCentre::code)
        .first()
        .await?;
    Ok(centre.map(|c| {
        json!({
            "id": c.id,
            "code": c.code,
            "name": c.name,
        })
    }))
}

pub fn assigned_centres_missing(value: &Option<Value>) -> bool {
    match value {
        None | Some(Value::Null) => true,
        Some(Value::Array(items)) if items.is_empty() => true,
        _ => false,
    }
}

pub async fn create_centre(
    actor: &User,
    code: String,
    name: String,
    centre_type: String,
    owner_college_id: Option<Uuid>,
    capacity: i32,
    city: Option<String>,
    country: Option<String>,
    address: Option<String>,
) -> laravel::Result<Result<Value, &'static str>> {
    let mut owner = owner_college_id;
    if centre_type == "college_owned" && owner.is_none() {
        return Ok(Err("College-owned centres require owner_college_id."));
    }
    if centre_type == "commercial" {
        owner = None;
    }

    // V1: one college ⇒ one college-owned home centre.
    if centre_type == "college_owned" {
        if let Some(college_id) = owner {
            let existing = ExaminationCentre::query()
                .filter(ExaminationCentre::owner_college_id.eq(college_id))
                .filter(ExaminationCentre::centre_type.eq("college_owned".to_string()))
                .first()
                .await?;
            if existing.is_some() {
                return Ok(Err(
                    "This college already has an exam venue. V1 allows one college-owned venue.",
                ));
            }
        }
    }

    let id = laravel::str::uuid7();
    create!(ExaminationCentre {
        id,
        code,
        name,
        centre_type: centre_type.clone(),
        owner_college_id: owner,
        admin_user_id: Some(actor.id),
        city,
        country,
        address,
        capacity,
        status: "pending".to_string(),
        sync_status: "unknown".to_string(),
        last_seen_at: None::<laravel::time::Timestamp>,
        approved_at: None::<laravel::time::Timestamp>,
        activated_at: None::<laravel::time::Timestamp>,
        meta: None::<Json<Value>>,
    })
    .await?;

    if centre_type == "college_owned" {
        if let Some(college_id) = owner {
            create!(CentreCollegeAuthorization {
                id: laravel::str::uuid7(),
                centre_id: id,
                college_id,
                status: "authorized".to_string(),
                authorized_by: Some(actor.id),
                authorized_at: Some(laravel::now()),
                notes: Some("Owner college authorization".to_string()),
            })
            .await?;
        }
    }

    record(id, actor, "created", None, Some("pending"), None, None, None).await?;
    Ok(Ok(load_detail(id).await?))
}

pub async fn approve(
    mut centre: ExaminationCentre,
    actor: &User,
) -> laravel::Result<Result<Value, &'static str>> {
    if !matches!(centre.status.as_str(), "pending" | "suspended") {
        return Ok(Err("Only pending/suspended centres can be approved."));
    }
    let from = centre.status.clone();
    update!(centre {
        status: "approved".to_string(),
        approved_at: Some(laravel::now()),
    })
    .await?;
    record(
        centre.id,
        actor,
        "approved",
        Some(from),
        Some("approved"),
        None,
        None,
        None,
    )
    .await?;
    Ok(Ok(load_detail(centre.id).await?))
}

pub async fn activate(
    mut centre: ExaminationCentre,
    actor: &User,
) -> laravel::Result<Result<Value, &'static str>> {
    if !matches!(centre.status.as_str(), "approved" | "suspended") {
        return Ok(Err("Centre must be approved before activation."));
    }
    let from = centre.status.clone();
    let sync = if centre.sync_status == "unknown" {
        "healthy".to_string()
    } else {
        centre.sync_status.clone()
    };
    update!(centre {
        status: "active".to_string(),
        activated_at: Some(laravel::now()),
        sync_status: sync,
    })
    .await?;
    record(
        centre.id,
        actor,
        "activated",
        Some(from),
        Some("active"),
        None,
        None,
        None,
    )
    .await?;
    Ok(Ok(load_detail(centre.id).await?))
}

pub async fn suspend(
    mut centre: ExaminationCentre,
    actor: &User,
    notes: Option<String>,
) -> laravel::Result<Result<Value, &'static str>> {
    if !matches!(centre.status.as_str(), "active" | "approved") {
        return Ok(Err("Only active/approved centres can be suspended."));
    }
    let from = centre.status.clone();
    update!(centre { status: "suspended".to_string() }).await?;
    record(
        centre.id,
        actor,
        "suspended",
        Some(from),
        Some("suspended"),
        notes,
        None,
        None,
    )
    .await?;
    Ok(Ok(load_detail(centre.id).await?))
}

pub async fn authorize_college(
    centre: &ExaminationCentre,
    college_id: Uuid,
    actor: &User,
    notes: Option<String>,
) -> laravel::Result<Result<Value, &'static str>> {
    if centre.centre_type == "college_owned" && centre.owner_college_id != Some(college_id) {
        return Ok(Err(
            "College-owned centres cannot be authorized to other colleges.",
        ));
    }

    let existing = CentreCollegeAuthorization::query()
        .filter(CentreCollegeAuthorization::centre_id.eq(centre.id))
        .filter(CentreCollegeAuthorization::college_id.eq(college_id))
        .first()
        .await?;

    if let Some(mut auth) = existing {
        update!(auth {
            status: "authorized".to_string(),
            authorized_by: Some(actor.id),
            authorized_at: Some(laravel::now()),
            notes: notes.clone(),
        })
        .await?;
    } else {
        create!(CentreCollegeAuthorization {
            id: laravel::str::uuid7(),
            centre_id: centre.id,
            college_id,
            status: "authorized".to_string(),
            authorized_by: Some(actor.id),
            authorized_at: Some(laravel::now()),
            notes: notes.clone(),
        })
        .await?;
    }

    record(
        centre.id,
        actor,
        "college_authorized",
        Some(centre.status.clone()),
        Some(centre.status.as_str()),
        notes,
        Some(json!({ "college_id": college_id })),
        None,
    )
    .await?;
    Ok(Ok(load_detail(centre.id).await?))
}

pub async fn register_server(
    centre: &ExaminationCentre,
    actor: &User,
    server_code: String,
    hostname: Option<String>,
    software_version: Option<String>,
) -> laravel::Result<Result<(CentreServer, String), &'static str>> {
    if matches!(centre.status.as_str(), "revoked" | "pending") {
        return Ok(Err(
            "Centre must be approved/active before registering servers.",
        ));
    }

    let client_id = format!("ctr_{}", laravel::str::random(16).to_ascii_lowercase());
    let plain_secret = laravel::str::random(48);
    let hash: PasswordHash = hash::make(&plain_secret).await?;

    let server = create!(CentreServer {
        id: laravel::str::uuid7(),
        centre_id: centre.id,
        server_code,
        hostname,
        device_identity: None::<String>,
        software_version,
        client_id,
        client_secret_hash: hash.0,
        status: "pending".to_string(),
        activated_at: None::<laravel::time::Timestamp>,
        revoked_at: None::<laravel::time::Timestamp>,
        last_heartbeat_at: None::<laravel::time::Timestamp>,
        meta: None::<Json<Value>>,
    })
    .await?;

    record(
        centre.id,
        actor,
        "server_registered",
        None,
        Some("pending"),
        None,
        Some(json!({ "server_id": server.id })),
        Some(server.id),
    )
    .await?;

    Ok(Ok((server, plain_secret)))
}

pub async fn activate_server(
    mut server: CentreServer,
    actor: &User,
) -> laravel::Result<Result<CentreServer, &'static str>> {
    if server.status == "revoked" {
        return Ok(Err("Revoked servers cannot be activated."));
    }
    let from = server.status.clone();
    update!(server {
        status: "active".to_string(),
        activated_at: Some(laravel::now()),
        revoked_at: None::<laravel::time::Timestamp>,
    })
    .await?;
    record(
        server.centre_id,
        actor,
        "server_activated",
        Some(from),
        Some("active"),
        None,
        Some(json!({ "server_id": server.id })),
        Some(server.id),
    )
    .await?;
    Ok(Ok(server))
}

pub async fn revoke_server(
    mut server: CentreServer,
    actor: &User,
    notes: Option<String>,
) -> laravel::Result<CentreServer> {
    let from = server.status.clone();
    update!(server {
        status: "revoked".to_string(),
        revoked_at: Some(laravel::now()),
    })
    .await?;
    record(
        server.centre_id,
        actor,
        "server_revoked",
        Some(from),
        Some("revoked"),
        notes,
        Some(json!({ "server_id": server.id })),
        Some(server.id),
    )
    .await?;
    Ok(server)
}

pub async fn heartbeat(
    mut server: CentreServer,
    sync_status: Option<String>,
    software_version: Option<String>,
    hostname: Option<String>,
) -> laravel::Result<Result<CentreServer, &'static str>> {
    if server.status != "active" {
        return Ok(Err("Only active servers can heartbeat."));
    }
    update!(server {
        last_heartbeat_at: Some(laravel::now()),
        software_version: software_version.or(server.software_version.clone()),
        hostname: hostname.or(server.hostname.clone()),
    })
    .await?;

    if let Some(mut centre) = ExaminationCentre::query()
        .filter(ExaminationCentre::id.eq(server.centre_id))
        .first()
        .await?
    {
        update!(centre {
            last_seen_at: Some(laravel::now()),
            sync_status: sync_status.unwrap_or_else(|| "healthy".to_string()),
        })
        .await?;
    }
    Ok(Ok(server))
}

pub async fn centres_for_college(college_id: Uuid) -> laravel::Result<Vec<Value>> {
    let owned = ExaminationCentre::query()
        .filter(ExaminationCentre::owner_college_id.eq(college_id))
        .filter(
            ExaminationCentre::status.eq("approved".to_string())
                | ExaminationCentre::status.eq("active".to_string()),
        )
        .get()
        .await?;

    let auth_rows = CentreCollegeAuthorization::query()
        .filter(CentreCollegeAuthorization::college_id.eq(college_id))
        .filter(CentreCollegeAuthorization::status.eq("authorized".to_string()))
        .get()
        .await?;
    let mut centre_ids: Vec<Uuid> = auth_rows.iter().map(|a| a.centre_id).collect();
    for c in &owned {
        if !centre_ids.contains(&c.id) {
            centre_ids.push(c.id);
        }
    }

    let mut out = Vec::new();
    for id in centre_ids {
        let Some(centre) = ExaminationCentre::query()
            .filter(ExaminationCentre::id.eq(id))
            .filter(
                ExaminationCentre::status.eq("approved".to_string())
                    | ExaminationCentre::status.eq("active".to_string()),
            )
            .first()
            .await?
        else {
            continue;
        };
        let servers = CentreServer::query()
            .filter(CentreServer::centre_id.eq(centre.id))
            .get()
            .await?
            .len();
        let auths = CentreCollegeAuthorization::query()
            .filter(CentreCollegeAuthorization::centre_id.eq(centre.id))
            .get()
            .await?
            .len();
        out.push(centre_presenter::summary(&centre, servers, auths));
    }
    out.sort_by(|a, b| {
        a["code"]
            .as_str()
            .unwrap_or("")
            .cmp(b["code"].as_str().unwrap_or(""))
    });
    Ok(out)
}

async fn record(
    centre_id: Uuid,
    actor: &User,
    action: &str,
    from: Option<String>,
    to: Option<&str>,
    notes: Option<String>,
    meta: Option<Value>,
    server_id: Option<Uuid>,
) -> laravel::Result<()> {
    create!(CentreStatusEvent {
        id: laravel::str::uuid7(),
        centre_id,
        server_id,
        actor_user_id: Some(actor.id),
        action: action.to_string(),
        from_status: from,
        to_status: to.map(|s| s.to_string()),
        notes,
        meta: meta.map(Json),
    })
    .await?;
    Ok(())
}

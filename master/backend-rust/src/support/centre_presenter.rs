use serde_json::{Value, json};

use crate::models::{CentreCollegeAuthorization, CentreServer, ExaminationCentre};

pub fn summary(centre: &ExaminationCentre, servers_count: usize, auths_count: usize) -> Value {
    json!({
        "id": centre.id,
        "code": centre.code,
        "name": centre.name,
        "type": centre.centre_type,
        "owner_college_id": centre.owner_college_id,
        "city": centre.city,
        "country": centre.country,
        "capacity": centre.capacity,
        "status": centre.status,
        "sync_status": centre.sync_status,
        "last_seen_at": centre.last_seen_at,
        "servers_count": servers_count,
        "authorizations_count": auths_count,
        "created_at": centre.created_at,
        "updated_at": centre.updated_at,
    })
}

pub fn detail(
    centre: &ExaminationCentre,
    authorizations: &[CentreCollegeAuthorization],
    servers: &[CentreServer],
) -> Value {
    let mut row = summary(centre, servers.len(), authorizations.len());
    let obj = row.as_object_mut().unwrap();
    obj.insert("address".into(), json!(centre.address));
    obj.insert("admin_user_id".into(), json!(centre.admin_user_id));
    obj.insert("approved_at".into(), json!(centre.approved_at));
    obj.insert("activated_at".into(), json!(centre.activated_at));
    obj.insert(
        "meta".into(),
        json!(centre.meta.as_ref().map(|m| (**m).clone())),
    );
    obj.insert(
        "authorizations".into(),
        json!(
            authorizations
                .iter()
                .map(|a| json!({
                    "id": a.id,
                    "college_id": a.college_id,
                    "college": {
                        "id": a.college.id,
                        "code": a.college.code,
                        "name": a.college.name,
                    },
                    "status": a.status,
                    "authorized_at": a.authorized_at,
                    "notes": a.notes,
                }))
                .collect::<Vec<_>>()
        ),
    );
    obj.insert(
        "servers".into(),
        json!(servers.iter().map(|s| server(s, None)).collect::<Vec<_>>()),
    );
    row
}

pub fn server(server: &CentreServer, plain_secret: Option<&str>) -> Value {
    let mut payload = json!({
        "id": server.id,
        "centre_id": server.centre_id,
        "server_code": server.server_code,
        "hostname": server.hostname,
        "device_identity": server.device_identity,
        "software_version": server.software_version,
        "client_id": server.client_id,
        "status": server.status,
        "activated_at": server.activated_at,
        "revoked_at": server.revoked_at,
        "last_heartbeat_at": server.last_heartbeat_at,
        "meta": server.meta.as_ref().map(|m| (**m).clone()),
        "created_at": server.created_at,
    });
    if let Some(secret) = plain_secret {
        let obj = payload.as_object_mut().unwrap();
        obj.insert("client_secret".into(), json!(secret));
        obj.insert(
            "secret_note".into(),
            json!("Store this secret now. It will not be shown again."),
        );
    }
    payload
}

pub fn server_row(row: &CentreServer, centre: &ExaminationCentre) -> Value {
    let mut payload = server(row, None);
    let obj = payload.as_object_mut().unwrap();
    obj.insert(
        "centre".into(),
        json!({
            "id": centre.id,
            "code": centre.code,
            "name": centre.name,
            "status": centre.status,
            "type": centre.centre_type,
        }),
    );
    payload
}

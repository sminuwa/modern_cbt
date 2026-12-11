use serde_json::Value;
use std::fs;
use uuid::Uuid;

use crate::config::queue_dir;

pub fn enqueue_local(kind: &str, package_id: &str, payload: &Value) -> Result<String, String> {
    let dir = queue_dir()?;
    let id = Uuid::new_v4().to_string();
    let path = dir.join(format!("{id}.json"));
    let envelope = serde_json::json!({
        "id": id,
        "kind": kind,
        "package_id": package_id,
        "payload": payload,
        "created_at": chrono_now(),
    });
    fs::write(&path, serde_json::to_string_pretty(&envelope).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    Ok(id)
}

pub fn list_pending() -> Result<Vec<Value>, String> {
    let dir = queue_dir()?;
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(v) = serde_json::from_str::<Value>(&raw) {
                out.push(v);
            }
        }
    }
    Ok(out)
}

pub fn ack_local(id: &str) -> Result<(), String> {
    let path = queue_dir()?.join(format!("{id}.json"));
    if path.is_file() {
        fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn chrono_now() -> String {
    // Avoid chrono dep — RFC3339-ish UTC via system time is enough for local queue metadata.
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}

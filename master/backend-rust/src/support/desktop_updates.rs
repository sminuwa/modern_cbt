//! Desktop app update manifests (Centre Manager + Candidate Client).
//!
//! Configure via env `DESKTOP_UPDATES_JSON` (object keyed by app id), or fall back to
//! built-in defaults that never force an update in development.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformArtifact {
    pub url: String,
    pub signature: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppRelease {
    pub latest_version: String,
    #[serde(default = "default_min")]
    pub min_supported: String,
    #[serde(default)]
    pub force: bool,
    #[serde(default = "default_max_skips")]
    pub max_skips: u32,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub download_url: String,
    #[serde(default = "default_channel")]
    pub channel: String,
    /// Tauri updater platforms map, keys like `darwin-aarch64`, `windows-x86_64`.
    #[serde(default)]
    pub platforms: HashMap<String, PlatformArtifact>,
    #[serde(default)]
    pub pub_date: Option<String>,
}

fn default_min() -> String {
    "0.0.0".into()
}
fn default_max_skips() -> u32 {
    3
}
fn default_channel() -> String {
    "stable".into()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Catalog {
    #[serde(rename = "centre-manager", default)]
    centre_manager: Option<AppRelease>,
    #[serde(rename = "candidate-client", default)]
    candidate_client: Option<AppRelease>,
}

fn catalog() -> &'static Catalog {
    static CAT: OnceLock<Catalog> = OnceLock::new();
    CAT.get_or_init(|| {
        if let Ok(raw) = std::env::var("DESKTOP_UPDATES_JSON") {
            if let Ok(parsed) = serde_json::from_str::<Catalog>(&raw) {
                return parsed;
            }
        }
        Catalog {
            centre_manager: Some(AppRelease {
                latest_version: "0.1.0".into(),
                min_supported: "0.1.0".into(),
                force: false,
                max_skips: 3,
                title: "Centre Manager".into(),
                notes: String::new(),
                download_url: String::new(),
                channel: "stable".into(),
                platforms: HashMap::new(),
                pub_date: None,
            }),
            candidate_client: Some(AppRelease {
                latest_version: "0.1.0".into(),
                min_supported: "0.1.0".into(),
                force: false,
                max_skips: 3,
                title: "Candidate Client".into(),
                notes: String::new(),
                download_url: String::new(),
                channel: "stable".into(),
                platforms: HashMap::new(),
                pub_date: None,
            }),
        }
    })
}

fn release_for(app: &str) -> Result<&'static AppRelease, String> {
    match app {
        "centre-manager" | "centre_manager" | "manager" => catalog().centre_manager.as_ref(),
        "candidate-client" | "candidate_client" | "candidate" => {
            catalog().candidate_client.as_ref()
        }
        _ => None,
    }
    .ok_or_else(|| format!("Unknown desktop app `{app}`."))
}

/// Parse `1.2.3` / `1.2` / `1` into comparable tuple.
pub fn parse_version(raw: &str) -> Option<(u64, u64, u64)> {
    let cleaned = raw.trim().trim_start_matches('v');
    let mut parts = cleaned.split(|c| c == '.' || c == '-' || c == '+');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().unwrap_or(0);
    let patch = parts.next().unwrap_or("0").parse().unwrap_or(0);
    Some((major, minor, patch))
}

pub fn version_lt(a: &str, b: &str) -> bool {
    match (parse_version(a), parse_version(b)) {
        (Some(va), Some(vb)) => va < vb,
        _ => a.trim() != b.trim() && !a.is_empty(),
    }
}

pub fn evaluate(app: &str, current: &str) -> Result<Value, String> {
    let release = release_for(app)?;

    let current = if current.trim().is_empty() {
        "0.0.0"
    } else {
        current.trim()
    };
    let update_available = version_lt(current, &release.latest_version);
    let below_min = version_lt(current, &release.min_supported);
    let required = below_min || (update_available && release.force);
    let silent_ready = !release.platforms.is_empty();

    Ok(json!({
        "app": app,
        "current_version": current,
        "latest_version": release.latest_version,
        "min_supported": release.min_supported,
        "update_available": update_available,
        "required": required,
        "force": release.force,
        "below_min_supported": below_min,
        "max_skips": release.max_skips,
        "title": if release.title.is_empty() { app } else { release.title.as_str() },
        "notes": release.notes,
        "download_url": release.download_url,
        "channel": release.channel,
        "installer_ready": !release.download_url.trim().is_empty() || silent_ready,
        "silent_install_ready": silent_ready,
        "platforms": release.platforms.keys().cloned().collect::<Vec<_>>(),
        "policy": {
            "soft": update_available && !required,
            "hard": required,
            "defer_allowed": update_available && !required,
        }
    }))
}

/// Tauri updater static JSON. Returns `None` when no update for `current` (caller should 204).
pub fn tauri_manifest(
    app: &str,
    current: &str,
    target: Option<&str>,
    arch: Option<&str>,
) -> Result<Option<Value>, String> {
    let release = release_for(app)?;
    let current = if current.trim().is_empty() {
        "0.0.0"
    } else {
        current.trim()
    };
    if !version_lt(current, &release.latest_version) {
        return Ok(None);
    }
    if release.platforms.is_empty() {
        return Err(
            "No signed updater platforms configured for this app (set platforms in DESKTOP_UPDATES_JSON)."
                .into(),
        );
    }

    let mut platforms = Map::new();
    if let (Some(t), Some(a)) = (target, arch) {
        let want = format!("{t}-{a}");
        if let Some(art) = release.platforms.get(&want) {
            platforms.insert(
                want,
                json!({
                    "url": art.url,
                    "signature": art.signature,
                }),
            );
        }
    }
    if platforms.is_empty() {
        for (key, art) in &release.platforms {
            platforms.insert(
                key.clone(),
                json!({
                    "url": art.url,
                    "signature": art.signature,
                }),
            );
        }
    }

    Ok(Some(json!({
        "version": release.latest_version,
        "notes": release.notes,
        "pub_date": release.pub_date.clone().unwrap_or_else(|| laravel::now().to_string()),
        "platforms": platforms,
    })))
}

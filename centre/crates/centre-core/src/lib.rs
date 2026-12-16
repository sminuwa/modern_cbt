//! Shared Centre Runtime types and configuration helpers (Phases 10–11).

mod network;
mod sync_credentials;

pub use network::*;
pub use sync_credentials::*;

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;
use uuid::Uuid;

pub const SERVICE_NAME: &str = "CBT Centre Runtime";
pub const SERVICE_BIN: &str = "centre-runtime";
pub const DEFAULT_HOST: &str = "127.0.0.1";
pub const DEFAULT_PORT: u16 = 9080;
pub const PHASE_LABEL: &str = "13";

#[derive(Debug, Clone)]
pub struct RuntimeConfig {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub admin_token: String,
    pub require_loopback_db: bool,
    pub bind_admin_loopback_only: bool,
    pub centre_name: String,
    pub discovery_enabled: bool,
    pub discovery_udp_port: u16,
    pub master_base_url: Option<String>,
    pub centre_client_id: Option<String>,
    pub centre_client_secret: Option<String>,
    pub centre_data_dir: String,
    pub sync_data_dir: String,
    /// Shared secret for workstation register/heartbeat on the LAN.
    pub workstation_join_secret: String,
}

impl RuntimeConfig {
    pub fn from_env() -> Result<Self> {
        let host = std::env::var("HOST").unwrap_or_else(|_| DEFAULT_HOST.into());
        let port: u16 = std::env::var("PORT")
            .unwrap_or_else(|_| DEFAULT_PORT.to_string())
            .parse()
            .context("PORT must be a number")?;
        let admin_token = std::env::var("ADMIN_TOKEN").unwrap_or_else(|_| {
            "dev-admin-token-change-me".into()
        });
        let require_loopback_db = env_truthy("REQUIRE_LOOPBACK_DB", true);
        let bind_admin_loopback_only = env_truthy("BIND_ADMIN_LOOPBACK_ONLY", true);
        let centre_name =
            std::env::var("CENTRE_NAME").unwrap_or_else(|_| "CBT Examination Centre".into());
        let discovery_enabled = env_truthy("DISCOVERY_ENABLED", true);
        let discovery_udp_port: u16 = std::env::var("DISCOVERY_UDP_PORT")
            .unwrap_or_else(|_| DISCOVERY_UDP_PORT.to_string())
            .parse()
            .context("DISCOVERY_UDP_PORT must be a number")?;
        let centre_data_dir = std::env::var("CENTRE_DATA_DIR").unwrap_or_else(|_| "./data".into());
        let sync_data_dir = std::env::var("SYNC_DATA_DIR")
            .unwrap_or_else(|_| format!("{centre_data_dir}/sync"));
        let database_url = resolve_database_url(&centre_data_dir);
        let workstation_join_secret = std::env::var("WORKSTATION_JOIN_SECRET")
            .unwrap_or_else(|_| admin_token.clone());

        // Env defaults; persisted Manager credentials override any field they set.
        let env_creds = SyncCredentials {
            master_base_url: std::env::var("MASTER_BASE_URL").ok().filter(|s| !s.is_empty()),
            centre_client_id: std::env::var("CENTRE_CLIENT_ID").ok().filter(|s| !s.is_empty()),
            centre_client_secret: std::env::var("CENTRE_CLIENT_SECRET")
                .ok()
                .filter(|s| !s.is_empty()),
            ..Default::default()
        };
        let file_creds = load_sync_credentials(&centre_data_dir).unwrap_or(None);
        let creds = merge_credentials(env_creds, file_creds);
        let centre_name = creds
            .centre_name
            .clone()
            .unwrap_or(centre_name);

        let cfg = Self {
            host,
            port,
            database_url,
            admin_token,
            require_loopback_db,
            bind_admin_loopback_only,
            centre_name,
            discovery_enabled,
            discovery_udp_port,
            master_base_url: creds.master_base_url,
            centre_client_id: creds.centre_client_id,
            centre_client_secret: creds.centre_client_secret,
            centre_data_dir,
            sync_data_dir,
            workstation_join_secret,
        };
        cfg.validate_database_host()?;
        Ok(cfg)
    }

    pub fn sync_credentials(&self) -> SyncCredentials {
        let file = load_sync_credentials(&self.centre_data_dir).ok().flatten();
        SyncCredentials {
            master_base_url: self.master_base_url.clone(),
            centre_client_id: self.centre_client_id.clone(),
            centre_client_secret: self.centre_client_secret.clone(),
            centre_name: Some(self.centre_name.clone())
                .filter(|s| !s.is_empty())
                .or_else(|| file.as_ref().and_then(|f| f.centre_name.clone())),
            centre_code: file.as_ref().and_then(|f| f.centre_code.clone()),
            college_name: file.as_ref().and_then(|f| f.college_name.clone()),
            college_code: file.as_ref().and_then(|f| f.college_code.clone()),
        }
    }

    pub fn listen_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    pub fn base_url(&self) -> String {
        format!("http://{}:{}", self.host, self.port)
    }

    /// SQLite files are always local. Remote SQL URLs must stay on loopback.
    pub fn validate_database_host(&self) -> Result<()> {
        if self.database_url.starts_with("sqlite:") || !self.require_loopback_db {
            return Ok(());
        }
        let parsed = url::Url::parse(&self.database_url).context("DATABASE_URL is not a valid URL")?;
        let host = parsed.host_str().unwrap_or("");
        if is_loopback_host(host) {
            Ok(())
        } else {
            bail!(
                "DATABASE_URL host `{host}` is not loopback; set REQUIRE_LOOPBACK_DB=false only for controlled installs"
            )
        }
    }
}

/// Centre operations live in one SQLite file. A `postgres://` URL from an older install is ignored.
pub fn resolve_database_url(centre_data_dir: &str) -> String {
    let configured = std::env::var("DATABASE_URL").unwrap_or_default();
    let configured = configured.trim();
    if configured.starts_with("sqlite:") {
        return configured.to_string();
    }
    sqlite_file_url(&PathBuf::from(centre_data_dir).join("centre.db"))
}

pub fn sqlite_file_url(path: &Path) -> String {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    };
    let text = absolute.to_string_lossy().replace('\\', "/");
    if text.starts_with('/') {
        format!("sqlite://{text}")
    } else {
        format!("sqlite:///{text}")
    }
}

fn env_truthy(key: &str, default: bool) -> bool {
    match std::env::var(key) {
        Ok(v) => matches!(
            v.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        ),
        Err(_) => default,
    }
}

pub fn is_loopback_host(host: &str) -> bool {
    matches!(
        host,
        "127.0.0.1" | "::1" | "localhost" | "0:0:0:0:0:0:0:1"
    )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicStatus {
    pub service: String,
    pub status: String,
    pub instance_id: Uuid,
    pub phase: String,
    pub version: String,
    pub uptime_secs: u64,
    pub bind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadyStatus {
    pub ready: bool,
    pub database: ComponentHealth,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentHealth {
    pub ok: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminRuntimeOverview {
    pub service: String,
    pub status: String,
    pub instance_id: Uuid,
    pub phase: String,
    pub version: String,
    pub uptime_secs: u64,
    pub bind: String,
    pub database: ComponentHealth,
    pub postgres_loopback_enforced: bool,
    pub process_mode: String,
    pub manager_note: String,
}

pub fn uptime_secs(started: std::time::Instant) -> u64 {
    Duration::from_secs(started.elapsed().as_secs()).as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_hosts() {
        assert!(is_loopback_host("127.0.0.1"));
        assert!(is_loopback_host("localhost"));
        assert!(!is_loopback_host("192.168.1.10"));
    }

    #[test]
    fn rejects_lan_database_when_enforced() {
        let cfg = RuntimeConfig {
            host: "127.0.0.1".into(),
            port: 9080,
            database_url: "postgres://postgres@192.168.1.5:5432/cbt_centre".into(),
            admin_token: "x".into(),
            require_loopback_db: true,
            bind_admin_loopback_only: true,
            centre_name: "Test".into(),
            discovery_enabled: true,
            discovery_udp_port: DISCOVERY_UDP_PORT,
            master_base_url: None,
            centre_client_id: None,
            centre_client_secret: None,
            centre_data_dir: "./data".into(),
            sync_data_dir: "./data/sync".into(),
            workstation_join_secret: "x".into(),
        };
        assert!(cfg.validate_database_host().is_err());
    }
}

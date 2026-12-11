//! Persisted Master sync credentials (editable from Centre Manager).

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SyncCredentials {
    #[serde(default)]
    pub master_base_url: Option<String>,
    #[serde(default)]
    pub centre_client_id: Option<String>,
    #[serde(default)]
    pub centre_client_secret: Option<String>,
    /// Venue / examination centre name from Master (used as local hall label).
    #[serde(default)]
    pub centre_name: Option<String>,
    /// Venue code from Master.
    #[serde(default)]
    pub centre_code: Option<String>,
    /// Owning / authorized college name from Master.
    #[serde(default)]
    pub college_name: Option<String>,
    /// College code from Master.
    #[serde(default)]
    pub college_code: Option<String>,
}

impl SyncCredentials {
    pub fn is_configured(&self) -> bool {
        non_empty(self.master_base_url.as_deref())
            && non_empty(self.centre_client_id.as_deref())
            && non_empty(self.centre_client_secret.as_deref())
    }

    pub fn normalize(mut self) -> Self {
        self.master_base_url = trim_opt(self.master_base_url);
        self.centre_client_id = trim_opt(self.centre_client_id);
        self.centre_client_secret = trim_opt(self.centre_client_secret);
        self.centre_name = trim_opt(self.centre_name);
        self.centre_code = trim_opt(self.centre_code);
        self.college_name = trim_opt(self.college_name);
        self.college_code = trim_opt(self.college_code);
        self
    }
}

fn non_empty(v: Option<&str>) -> bool {
    v.map(|s| !s.trim().is_empty()).unwrap_or(false)
}

fn trim_opt(v: Option<String>) -> Option<String> {
    v.and_then(|s| {
        let t = s.trim().to_string();
        if t.is_empty() {
            None
        } else {
            Some(t)
        }
    })
}

pub fn sync_credentials_path(centre_data_dir: &str) -> PathBuf {
    Path::new(centre_data_dir).join("sync_credentials.json")
}

pub fn load_sync_credentials(centre_data_dir: &str) -> Result<Option<SyncCredentials>> {
    let path = sync_credentials_path(centre_data_dir);
    if !path.exists() {
        return Ok(None);
    }
    let raw = std::fs::read_to_string(&path)
        .with_context(|| format!("read {}", path.display()))?;
    let creds: SyncCredentials = serde_json::from_str(&raw)
        .with_context(|| format!("parse {}", path.display()))?;
    Ok(Some(creds.normalize()))
}

pub fn save_sync_credentials(centre_data_dir: &str, creds: &SyncCredentials) -> Result<()> {
    let dir = Path::new(centre_data_dir);
    std::fs::create_dir_all(dir)
        .with_context(|| format!("create {}", dir.display()))?;
    let path = sync_credentials_path(centre_data_dir);
    let normalized = creds.clone().normalize();
    let json = serde_json::to_string_pretty(&normalized)?;
    std::fs::write(&path, json).with_context(|| format!("write {}", path.display()))?;
    Ok(())
}

pub fn clear_sync_credentials(centre_data_dir: &str) -> Result<()> {
    let path = sync_credentials_path(centre_data_dir);
    if path.exists() {
        std::fs::remove_file(&path).with_context(|| format!("remove {}", path.display()))?;
    }
    Ok(())
}

/// Merge file credentials over env defaults. File wins for any field it sets.
pub fn merge_credentials(env: SyncCredentials, file: Option<SyncCredentials>) -> SyncCredentials {
    let Some(file) = file else {
        return env.normalize();
    };
    SyncCredentials {
        master_base_url: file
            .master_base_url
            .or(env.master_base_url),
        centre_client_id: file
            .centre_client_id
            .or(env.centre_client_id),
        centre_client_secret: file
            .centre_client_secret
            .or(env.centre_client_secret),
        centre_name: file.centre_name.or(env.centre_name),
        centre_code: file.centre_code.or(env.centre_code),
        college_name: file.college_name.or(env.college_name),
        college_code: file.college_code.or(env.college_code),
    }
    .normalize()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configured_requires_all_three() {
        let mut c = SyncCredentials {
            master_base_url: Some("http://127.0.0.1:8001".into()),
            centre_client_id: Some("ctr_x".into()),
            centre_client_secret: Some("secret".into()),
            centre_name: None,
            centre_code: None,
            college_name: None,
            college_code: None,
        };
        assert!(c.is_configured());
        c.centre_client_secret = None;
        assert!(!c.is_configured());
    }

    #[test]
    fn file_overrides_env() {
        let env = SyncCredentials {
            master_base_url: Some("http://env".into()),
            centre_client_id: Some("env_id".into()),
            centre_client_secret: Some("env_secret".into()),
            centre_name: Some("Env Hall".into()),
            centre_code: None,
            college_name: None,
            college_code: None,
        };
        let file = SyncCredentials {
            master_base_url: Some("http://file".into()),
            centre_client_id: Some("file_id".into()),
            centre_client_secret: None,
            centre_name: None,
            centre_code: None,
            college_name: None,
            college_code: None,
        };
        let merged = merge_credentials(env, Some(file));
        assert_eq!(merged.master_base_url.as_deref(), Some("http://file"));
        assert_eq!(merged.centre_client_id.as_deref(), Some("file_id"));
        assert_eq!(merged.centre_client_secret.as_deref(), Some("env_secret"));
        assert_eq!(merged.centre_name.as_deref(), Some("Env Hall"));
    }
}

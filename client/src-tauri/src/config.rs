use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientConfig {
    pub runtime_base_url: String,
    pub join_token: String,
    pub device_id: String,
    pub display_name: String,
    pub centre_name: Option<String>,
    pub identity_fingerprint: Option<String>,
    pub registered: bool,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            runtime_base_url: "http://127.0.0.1:9080".into(),
            join_token: String::new(),
            device_id: uuid::Uuid::new_v4().to_string(),
            display_name: hostname_fallback(),
            centre_name: None,
            identity_fingerprint: None,
            registered: false,
        }
    }
}

fn hostname_fallback() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "Exam-PC".into())
}

fn config_path() -> Result<PathBuf, String> {
    let base = dirs::data_local_dir()
        .or_else(dirs::home_dir)
        .ok_or_else(|| "Cannot resolve local data directory".to_string())?;
    let dir = base.join("cbt-candidate-client");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("config.json"))
}

pub fn load_config() -> Result<ClientConfig, String> {
    let path = config_path()?;
    if !path.is_file() {
        let cfg = ClientConfig::default();
        save_config(&cfg)?;
        return Ok(cfg);
    }
    let raw = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}

pub fn save_config(cfg: &ClientConfig) -> Result<(), String> {
    let path = config_path()?;
    let raw = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(path, raw).map_err(|e| e.to_string())
}

pub fn queue_dir() -> Result<PathBuf, String> {
    let base = dirs::data_local_dir()
        .or_else(dirs::home_dir)
        .ok_or_else(|| "Cannot resolve local data directory".to_string())?;
    let dir = base.join("cbt-candidate-client").join("answer-queue");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

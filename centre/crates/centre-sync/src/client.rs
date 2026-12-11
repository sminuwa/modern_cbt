use anyhow::{bail, Context, Result};
use cbt_common::sync::ManifestResponse;
use reqwest::header::{CONTENT_RANGE, RANGE};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::verify::SigningKeyInfo;

#[derive(Debug, Clone)]
pub struct SyncClientConfig {
    pub base_url: String,
    pub client_id: String,
    pub client_secret: String,
}

#[derive(Clone)]
pub struct MasterSyncClient {
    http: reqwest::Client,
    cfg: SyncClientConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageBundle {
    pub manifest: Value,
    pub signature: Value,
    pub payload: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventsAckResponse {
    pub acked: Vec<Uuid>,
    pub duplicates: Vec<Uuid>,
    pub rejected: Vec<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasterCentreIdentity {
    pub centre: MasterCentreInfo,
    pub server: MasterServerInfo,
    #[serde(default)]
    pub master_base: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasterCentreInfo {
    pub id: String,
    pub code: String,
    /// Venue / examination centre name.
    pub name: String,
    pub status: String,
    #[serde(default, rename = "type")]
    pub centre_type: Option<String>,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default)]
    pub city: Option<String>,
    #[serde(default)]
    pub country: Option<String>,
    #[serde(default)]
    pub capacity: Option<i32>,
    #[serde(default)]
    pub college_id: Option<String>,
    #[serde(default)]
    pub college_code: Option<String>,
    #[serde(default)]
    pub college_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasterServerInfo {
    pub id: String,
    pub server_code: String,
    pub client_id: String,
    pub status: String,
}

impl MasterSyncClient {
    pub fn new(cfg: SyncClientConfig) -> Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()
            .context("build sync http client")?;
        Ok(Self { http, cfg })
    }

    fn url(&self, path: &str) -> String {
        format!(
            "{}/{}",
            self.cfg.base_url.trim_end_matches('/'),
            path.trim_start_matches('/')
        )
    }

    async fn get(&self, path: &str) -> Result<reqwest::Response> {
        let resp = self
            .http
            .get(self.url(path))
            .basic_auth(&self.cfg.client_id, Some(&self.cfg.client_secret))
            .send()
            .await
            .context("master GET failed")?;
        Ok(resp)
    }

    pub async fn probe_reachable(&self) -> bool {
        self.fetch_me()
            .await
            .map(|_| true)
            .unwrap_or(false)
    }

    /// Master centre + server identity for the configured Basic credentials.
    pub async fn fetch_me(&self) -> Result<MasterCentreIdentity> {
        let resp = self.get("/api/v1/centre-sync/me").await?;
        if !resp.status().is_success() {
            bail!("{}", master_http_error("centre-sync/me", resp).await);
        }
        let raw: Value = resp.json().await.context("centre-sync/me JSON")?;
        let centre = raw
            .get("centre")
            .ok_or_else(|| anyhow::anyhow!("centre-sync/me missing centre"))?;
        let server = raw
            .get("server")
            .ok_or_else(|| anyhow::anyhow!("centre-sync/me missing server"))?;
        Ok(MasterCentreIdentity {
            centre: MasterCentreInfo {
                id: json_id(centre.get("id")),
                code: json_str(centre.get("code")),
                name: json_str(centre.get("name")),
                status: json_str(centre.get("status")),
                centre_type: json_opt_str(centre.get("type")),
                address: json_opt_str(centre.get("address")),
                city: json_opt_str(centre.get("city")),
                country: json_opt_str(centre.get("country")),
                capacity: centre
                    .get("capacity")
                    .and_then(|v| v.as_i64())
                    .map(|n| n as i32),
                college_id: json_opt_str(centre.get("college_id")),
                college_code: json_opt_str(centre.get("college_code")),
                college_name: json_opt_str(centre.get("college_name")),
            },
            server: MasterServerInfo {
                id: json_id(server.get("id")),
                server_code: json_str(server.get("server_code")),
                client_id: json_str(server.get("client_id")),
                status: json_str(server.get("status")),
            },
            master_base: raw.get("master_base").cloned(),
        })
    }

    pub async fn signing_key(&self) -> Result<SigningKeyInfo> {
        let resp = self.get("/api/v1/centre-sync/signing-key").await?;
        if !resp.status().is_success() {
            bail!("{}", master_http_error("signing-key", resp).await);
        }
        Ok(resp.json().await?)
    }

    pub async fn manifest(&self, since: Option<&str>) -> Result<ManifestResponse> {
        let path = match since {
            Some(s) if !s.is_empty() => format!("/api/v1/centre-sync/manifest?since={s}"),
            _ => "/api/v1/centre-sync/manifest".into(),
        };
        let resp = self.get(&path).await?;
        if !resp.status().is_success() {
            bail!("{}", master_http_error("manifest", resp).await);
        }
        Ok(resp.json().await?)
    }

    /// Download package body, optionally resuming with Range.
    pub async fn download_package_chunk(
        &self,
        package_id: &str,
        offset: u64,
    ) -> Result<(Vec<u8>, Option<u64>, bool)> {
        let path = format!("/api/v1/centre-sync/packages/{package_id}");
        let mut req = self
            .http
            .get(self.url(&path))
            .basic_auth(&self.cfg.client_id, Some(&self.cfg.client_secret));
        if offset > 0 {
            req = req.header(RANGE, format!("bytes={offset}-"));
        }
        let resp = req.send().await.context("package download failed")?;
        let status = resp.status();
        if status == StatusCode::NOT_FOUND {
            bail!("package {package_id} not found or not assigned to this centre");
        }
        if !(status.is_success() || status == StatusCode::PARTIAL_CONTENT) {
            bail!("package download HTTP {status}");
        }
        let complete = status == StatusCode::OK;
        let total = resp
            .headers()
            .get(CONTENT_RANGE)
            .and_then(|v| v.to_str().ok())
            .and_then(parse_content_range_total);
        let bytes = resp.bytes().await?.to_vec();
        Ok((bytes, total, complete || offset == 0))
    }

    pub async fn download_package_json(&self, package_id: &str) -> Result<PackageBundle> {
        let path = format!("/api/v1/centre-sync/packages/{package_id}");
        let resp = self.get(&path).await?;
        if !resp.status().is_success() {
            bail!("{}", master_http_error("package", resp).await);
        }
        Ok(resp.json().await?)
    }

    /// Registered candidates for a downloaded package (separate from signed paper).
    pub async fn fetch_roster(&self, package_id: &str) -> Result<Value> {
        let path = format!("/api/v1/centre-sync/packages/{package_id}/roster");
        let resp = self.get(&path).await?;
        if !resp.status().is_success() {
            bail!("{}", master_http_error("roster", resp).await);
        }
        Ok(resp.json().await.context("roster JSON")?)
    }

    pub async fn ack_package(&self, package_id: &str, content_sha256: &str) -> Result<()> {
        let path = format!("/api/v1/centre-sync/packages/{package_id}/ack");
        let resp = self
            .http
            .post(self.url(&path))
            .basic_auth(&self.cfg.client_id, Some(&self.cfg.client_secret))
            .json(&serde_json::json!({
                "verified": true,
                "content_sha256": content_sha256,
            }))
            .send()
            .await?;
        if !resp.status().is_success() {
            bail!("ack HTTP {}", resp.status());
        }
        Ok(())
    }

    pub async fn post_events(&self, events: &[Value]) -> Result<EventsAckResponse> {
        let resp = self
            .http
            .post(self.url("/api/v1/centre-sync/events"))
            .basic_auth(&self.cfg.client_id, Some(&self.cfg.client_secret))
            .json(&serde_json::json!({ "events": events }))
            .send()
            .await?;
        if !resp.status().is_success() {
            bail!("events HTTP {}", resp.status());
        }
        Ok(resp.json().await?)
    }
}

async fn master_http_error(label: &str, resp: reqwest::Response) -> String {
    let status = resp.status();
    let body = resp.text().await.unwrap_or_default();
    let message = serde_json::from_str::<Value>(&body)
        .ok()
        .and_then(|v| {
            v.pointer("/error/message")
                .and_then(|m| m.as_str())
                .map(str::to_string)
        })
        .filter(|s| !s.is_empty());
    match message {
        Some(msg) => format!("{label}: {msg} (HTTP {status})"),
        None if body.trim().is_empty() => format!("{label} HTTP {status}"),
        None => format!("{label} HTTP {status}: {body}"),
    }
}

fn parse_content_range_total(header: &str) -> Option<u64> {
    // bytes 0-99/1234
    let total = header.split('/').nth(1)?;
    total.parse().ok()
}

fn json_str(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string().trim_matches('"').to_string(),
        None => String::new(),
    }
}

fn json_opt_str(v: Option<&Value>) -> Option<String> {
    let s = json_str(v);
    if s.is_empty() || s == "null" {
        None
    } else {
        Some(s)
    }
}

fn json_id(v: Option<&Value>) -> String {
    json_str(v)
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::net::UdpSocket;
use std::time::Duration;

const DEFAULT_UDP_PORT: u16 = 49080;
const PROBE: &[u8] = b"CBT_DISCOVER?";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredCentre {
    pub centre_name: String,
    pub api_host: String,
    pub api_port: u16,
    pub identity_fingerprint: String,
    pub verify_hint: String,
    pub base_url: String,
    pub raw: Value,
}

pub fn discover_udp(timeout_ms: u64) -> Result<Vec<DiscoveredCentre>, String> {
    let sock = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    sock.set_broadcast(true).map_err(|e| e.to_string())?;
    sock.set_read_timeout(Some(Duration::from_millis(timeout_ms.max(300))))
        .map_err(|e| e.to_string())?;

    let port = std::env::var("CBT_DISCOVERY_UDP_PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_UDP_PORT);
    let _ = sock.send_to(PROBE, format!("255.255.255.255:{port}"));

    let mut found = Vec::new();
    let mut buf = [0u8; 4096];
    let deadline = std::time::Instant::now() + Duration::from_millis(timeout_ms.max(300));
    while std::time::Instant::now() < deadline {
        match sock.recv_from(&mut buf) {
            Ok((n, _addr)) => {
                if let Ok(v) = serde_json::from_slice::<Value>(&buf[..n]) {
                    if let Some(centre) = parse_beacon(&v) {
                        if !found
                            .iter()
                            .any(|c: &DiscoveredCentre| c.base_url == centre.base_url)
                        {
                            found.push(centre);
                        }
                    }
                }
            }
            Err(_) => break,
        }
    }
    Ok(found)
}

pub async fn discover_http(base_url: &str) -> Result<DiscoveredCentre, String> {
    let url = format!("{}/v1/discovery", base_url.trim_end_matches('/'));
    let res = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .map_err(|e| e.to_string())?
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Discovery failed: {e}"))?;
    if !res.status().is_success() {
        return Err(format!("Discovery HTTP {}", res.status()));
    }
    let v: Value = res.json().await.map_err(|e| e.to_string())?;
    parse_beacon(&v).ok_or_else(|| "Invalid discovery beacon".into())
}

fn parse_beacon(v: &Value) -> Option<DiscoveredCentre> {
    let centre_name = v
        .get("centre_name")
        .and_then(|x| x.as_str())
        .unwrap_or("Examination Centre")
        .to_string();
    let api_host = v.get("api_host").and_then(|x| x.as_str())?.to_string();
    let api_port = v.get("api_port").and_then(|x| x.as_u64()).unwrap_or(9080) as u16;
    let identity_fingerprint = v
        .get("identity_fingerprint")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let verify_hint = v
        .get("verify_hint")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let base_url = format!("http://{api_host}:{api_port}");
    Some(DiscoveredCentre {
        centre_name,
        api_host,
        api_port,
        identity_fingerprint,
        verify_hint,
        base_url,
        raw: v.clone(),
    })
}

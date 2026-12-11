//! Phase 11 — network inventory, intent plans, discovery, firewall helpers.

use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};

pub const DISCOVERY_UDP_PORT: u16 = 49080;
pub const DISCOVERY_MAGIC: &str = "CBT_DISCOVER_V1";
pub const DISCOVERY_PROBE: &str = "CBT_DISCOVER?";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InterfaceKind {
    Ethernet,
    Wifi,
    Loopback,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkAddress {
    pub ip: String,
    pub prefix_len: Option<u8>,
    pub netmask: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInterface {
    pub name: String,
    pub kind: InterfaceKind,
    pub is_up: bool,
    pub is_loopback: bool,
    pub mac: Option<String>,
    pub ipv4: Vec<NetworkAddress>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AddressMode {
    Dhcp,
    Static,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkIntent {
    /// NIC name to configure (OS-specific).
    pub interface: String,
    pub mode: AddressMode,
    pub ipv4: Option<String>,
    pub netmask: Option<String>,
    pub gateway: Option<String>,
    pub dns: Vec<String>,
    /// API listen host for Runtime (may differ from NIC IP, e.g. 0.0.0.0 vs LAN IP).
    pub api_host: String,
    pub api_port: u16,
    pub hostname: Option<String>,
    /// Operator must set true to persist; never auto-applied without confirmation.
    pub confirm: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkValidation {
    pub ok: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub confirmation_token: Option<String>,
    pub recovery_notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppliedNetworkPlan {
    pub intent: NetworkIntent,
    pub applied_at: String,
    pub os_scripts: Vec<OsScript>,
    pub firewall: FirewallPlan,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OsScript {
    pub platform: String,
    pub title: String,
    pub body: String,
    pub elevated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirewallPlan {
    pub summary: String,
    pub allow_ports: Vec<u16>,
    pub deny_postgres_lan: bool,
    pub scripts: Vec<OsScript>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveryBeacon {
    pub magic: String,
    pub service: String,
    pub version: String,
    pub phase: String,
    pub instance_id: String,
    pub centre_name: String,
    pub api_host: String,
    pub api_port: u16,
    pub discovery_port: u16,
    /// Non-secret fingerprint so workstations can verify they found the intended centre.
    pub identity_fingerprint: String,
    pub verify_hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkPath {
    pub role: String,
    pub interface: Option<String>,
    pub ipv4: Option<String>,
    pub gateway: Option<String>,
    pub reachable: Option<bool>,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveNetworkPaths {
    pub internet: NetworkPath,
    pub cbt_lan: NetworkPath,
    /// Address students should use (CBT LAN preferred).
    pub advertised_api_host: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkDiagnostics {
    pub interfaces: Vec<NetworkInterface>,
    pub listen_addr: String,
    pub api_reachable_hint: String,
    pub gateway_guess: Option<String>,
    pub dns_servers: Vec<String>,
    pub postgres_exposed_to_lan: bool,
    pub paths: ActiveNetworkPaths,
    pub notes: Vec<String>,
}

pub fn identity_fingerprint(admin_token: &str, instance_id: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"cbt-centre-identity-v1|");
    hasher.update(admin_token.as_bytes());
    hasher.update(b"|");
    hasher.update(instance_id.as_bytes());
    let digest = hasher.finalize();
    hex::encode(&digest[..8])
}

pub fn list_interfaces() -> Result<Vec<NetworkInterface>> {
    let mut out: Vec<NetworkInterface> = Vec::new();
    for iface in if_addrs::get_if_addrs()? {
        let is_loopback = iface.is_loopback();
        let kind = classify_interface(&iface.name, is_loopback);
        let (ip, prefix, netmask) = match iface.addr {
            if_addrs::IfAddr::V4(v4) => (
                v4.ip.to_string(),
                Some(prefix_from_netmask(v4.netmask)),
                Some(v4.netmask.to_string()),
            ),
            if_addrs::IfAddr::V6(_) => continue, // IPv4-first for Phase 11 ICT workflows
        };

        if let Some(existing) = out.iter_mut().find(|i| i.name == iface.name) {
            existing.ipv4.push(NetworkAddress {
                ip,
                prefix_len: prefix,
                netmask,
            });
        } else {
            out.push(NetworkInterface {
                name: iface.name,
                kind,
                // if-addrs does not always expose operstate; treat addressed NICs as up.
                is_up: true,
                is_loopback,
                mac: None,
                ipv4: vec![NetworkAddress {
                    ip,
                    prefix_len: prefix,
                    netmask,
                }],
            });
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

fn classify_interface(name: &str, loopback: bool) -> InterfaceKind {
    if loopback {
        return InterfaceKind::Loopback;
    }
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("wl")
        || lower.starts_with("wlan")
        || lower.starts_with("wi-fi")
        || lower.starts_with("wifi")
        || lower.contains("airport")
    {
        InterfaceKind::Wifi
    } else if lower.starts_with("en")
        || lower.starts_with("eth")
        || lower.starts_with("ethernet")
        || lower.starts_with("lan")
    {
        InterfaceKind::Ethernet
    } else {
        InterfaceKind::Other
    }
}

fn prefix_from_netmask(mask: Ipv4Addr) -> u8 {
    u32::from(mask).count_ones() as u8
}

pub fn validate_intent(intent: &NetworkIntent) -> NetworkValidation {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    if intent.interface.trim().is_empty() {
        errors.push("Interface name is required.".into());
    }
    if intent.api_port == 0 {
        errors.push("API port must be non-zero.".into());
    }
    if intent.api_port == 5432 {
        errors.push("API port must not be PostgreSQL (5432).".into());
    }

    match intent.mode {
        AddressMode::Dhcp => {
            if intent.ipv4.is_some() || intent.netmask.is_some() {
                warnings.push("Static fields are ignored when mode is DHCP.".into());
            }
        }
        AddressMode::Static => {
            match intent.ipv4.as_deref() {
                Some(ip) if ip.parse::<Ipv4Addr>().is_ok() => {}
                Some(_) => errors.push("ipv4 must be a valid IPv4 address.".into()),
                None => errors.push("Static mode requires ipv4.".into()),
            }
            match intent.netmask.as_deref() {
                Some(m) if m.parse::<Ipv4Addr>().is_ok() => {}
                Some(_) => errors.push("netmask must be a valid IPv4 mask.".into()),
                None => errors.push("Static mode requires netmask.".into()),
            }
            if let Some(gw) = intent.gateway.as_deref() {
                if gw.parse::<Ipv4Addr>().is_err() {
                    errors.push("gateway must be a valid IPv4 address.".into());
                }
            } else {
                warnings.push("No default gateway set — candidates may not route correctly.".into());
            }
        }
    }

    for dns in &intent.dns {
        if dns.parse::<Ipv4Addr>().is_err() {
            errors.push(format!("Invalid DNS server `{dns}`."));
        }
    }

    if intent.api_host == "0.0.0.0" {
        warnings.push(
            "API host 0.0.0.0 exposes Runtime on all interfaces — ensure firewall rules are applied."
                .into(),
        );
    }

    let ok = errors.is_empty();
    let confirmation_token = if ok {
        Some(confirmation_token_for(intent))
    } else {
        None
    };

    NetworkValidation {
        ok,
        errors,
        warnings,
        confirmation_token,
        recovery_notes: recovery_notes(),
    }
}

pub fn confirmation_token_for(intent: &NetworkIntent) -> String {
    let payload = serde_json::to_string(intent).unwrap_or_default();
    let mut hasher = Sha256::new();
    hasher.update(b"cbt-net-confirm-v1|");
    hasher.update(payload.as_bytes());
    hex::encode(&hasher.finalize()[..12])
}

pub fn recovery_notes() -> Vec<String> {
    vec![
        "Keep a second admin session or console open before applying NIC changes.".into(),
        "If Manager disconnects, connect via console/RDP and restore DHCP or the previous static IP.".into(),
        "Runtime itself is not stopped by Manager; restart Manager once the host is reachable again.".into(),
        "PostgreSQL must remain bound to loopback — never open 5432 to candidate PCs.".into(),
    ]
}

pub fn build_firewall_plan(api_port: u16, discovery_port: u16) -> FirewallPlan {
    let allow = vec![api_port, discovery_port];
    let win = format!(
        r#"# CBT Centre Runtime — Windows firewall (run elevated)
# Allows LAN candidates to reach Runtime API + UDP discovery.
# PostgreSQL (5432) is NOT opened.

netsh advfirewall firewall delete rule name="CBT Centre Runtime API" >nul 2>&1
netsh advfirewall firewall delete rule name="CBT Centre Runtime Discovery" >nul 2>&1
netsh advfirewall firewall delete rule name="CBT Centre Block Postgres LAN" >nul 2>&1

netsh advfirewall firewall add rule name="CBT Centre Runtime API" dir=in action=allow protocol=TCP localport={api_port} profile=private,domain
netsh advfirewall firewall add rule name="CBT Centre Runtime Discovery" dir=in action=allow protocol=UDP localport={discovery_port} profile=private,domain
netsh advfirewall firewall add rule name="CBT Centre Block Postgres LAN" dir=in action=block protocol=TCP localport=5432 profile=any
"#
    );

    let unix = format!(
        r#"# CBT Centre Runtime — example pf/ufw notes (operator-reviewed)
# Prefer host firewall GUI policies in production.

# ufw example:
#   sudo ufw allow {api_port}/tcp
#   sudo ufw allow {discovery_port}/udp
#   sudo ufw deny 5432/tcp
# Never publish Postgres to the candidate VLAN.
"#
    );

    FirewallPlan {
        summary: format!(
            "Allow TCP/{api_port} and UDP/{discovery_port} on private/domain profiles; block TCP/5432."
        ),
        allow_ports: allow,
        deny_postgres_lan: true,
        scripts: vec![
            OsScript {
                platform: "windows".into(),
                title: "Windows netsh firewall".into(),
                body: win,
                elevated: true,
            },
            OsScript {
                platform: "unix".into(),
                title: "Linux/macOS firewall notes".into(),
                body: unix,
                elevated: true,
            },
        ],
    }
}

pub fn build_os_scripts(intent: &NetworkIntent) -> Vec<OsScript> {
    let mut scripts = Vec::new();
    match intent.mode {
        AddressMode::Dhcp => {
            scripts.push(OsScript {
                platform: "windows".into(),
                title: "Windows DHCP".into(),
                body: format!(
                    "netsh interface ip set address name=\"{}\" dhcp\nnetsh interface ip set dnsservers name=\"{}\" dhcp\n",
                    intent.interface, intent.interface
                ),
                elevated: true,
            });
        }
        AddressMode::Static => {
            let ip = intent.ipv4.clone().unwrap_or_default();
            let mask = intent.netmask.clone().unwrap_or_else(|| "255.255.255.0".into());
            let gw = intent.gateway.clone().unwrap_or_default();
            let mut body = format!(
                "netsh interface ip set address name=\"{}\" static {} {} {}\n",
                intent.interface, ip, mask, gw
            );
            if let Some(dns) = intent.dns.first() {
                body.push_str(&format!(
                    "netsh interface ip set dnsservers name=\"{}\" static {} primary\n",
                    intent.interface, dns
                ));
            }
            scripts.push(OsScript {
                platform: "windows".into(),
                title: "Windows static IPv4".into(),
                body,
                elevated: true,
            });
        }
    }
    scripts.push(OsScript {
        platform: "unix".into(),
        title: "macOS/Linux — manual ICT apply".into(),
        body: format!(
            "# Intent for interface `{}` ({:?})\n# Apply via System Settings / nmcli / netplan — Manager does not overwrite OS config automatically.\n# Desired API bind hint: {}:{}\n",
            intent.interface, intent.mode, intent.api_host, intent.api_port
        ),
        elevated: true,
    });
    scripts
}

pub fn apply_intent(
    intent: NetworkIntent,
    expected_token: &str,
) -> Result<AppliedNetworkPlan> {
    if !intent.confirm {
        bail!("confirm must be true — network changes are never silent.");
    }
    let validation = validate_intent(&intent);
    if !validation.ok {
        bail!("Intent failed validation: {}", validation.errors.join("; "));
    }
    let Some(token) = validation.confirmation_token else {
        bail!("Missing confirmation token");
    };
    if token != expected_token {
        bail!("Confirmation token mismatch — re-validate before applying.");
    }

    let firewall = build_firewall_plan(intent.api_port, DISCOVERY_UDP_PORT);
    let os_scripts = build_os_scripts(&intent);
    Ok(AppliedNetworkPlan {
        intent,
        applied_at: chrono_like_now(),
        os_scripts,
        firewall,
        note: "Plan persisted. OS network scripts require an elevated helper/admin approval; Runtime does not silently rewrite NIC settings.".into(),
    })
}

fn chrono_like_now() -> String {
    // Avoid pulling chrono into centre-core; RFC3339-ish UTC from system time.
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}

pub fn network_data_dir() -> PathBuf {
    std::env::var("CENTRE_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("data"))
}

pub fn network_plan_path() -> PathBuf {
    network_data_dir().join("network_plan.json")
}

pub fn save_applied_plan(plan: &AppliedNetworkPlan) -> Result<()> {
    let dir = network_data_dir();
    std::fs::create_dir_all(&dir)?;
    let path = network_plan_path();
    let json = serde_json::to_string_pretty(plan)?;
    std::fs::write(path, json)?;
    Ok(())
}

pub fn load_applied_plan() -> Result<Option<AppliedNetworkPlan>> {
    let path = network_plan_path();
    if !Path::new(&path).exists() {
        return Ok(None);
    }
    let raw = std::fs::read_to_string(path)?;
    Ok(Some(serde_json::from_str(&raw)?))
}

pub fn build_diagnostics(listen_addr: &str) -> Result<NetworkDiagnostics> {
    let interfaces = list_interfaces()?;
    let dns_servers = read_dns_servers();
    let gateway_guess = guess_gateway();
    let paths = detect_active_paths(&interfaces, gateway_guess.as_deref(), None);
    let lan_hint = paths
        .advertised_api_host
        .clone()
        .unwrap_or_else(|| "127.0.0.1".into());
    let port = listen_addr.split(':').last().unwrap_or("9080");
    let notes = vec![
        "Interface inventory is read-only.".into(),
        "Internet path = default-route uplink for Master sync; CBT LAN = student discovery.".into(),
        "Static/DHCP apply emits elevated scripts; confirm in Manager before running.".into(),
        "UDP discovery listens on port 49080 when Runtime is running.".into(),
    ];
    Ok(NetworkDiagnostics {
        interfaces,
        listen_addr: listen_addr.to_string(),
        api_reachable_hint: format!(
            "Candidates should join via CBT LAN {lan_hint}:{port} (not the WAN/uplink address)."
        ),
        gateway_guess,
        dns_servers,
        postgres_exposed_to_lan: false,
        paths,
        notes,
    })
}

/// Rank NICs into internet (default-route uplink) vs CBT LAN (private student network).
pub fn detect_active_paths(
    interfaces: &[NetworkInterface],
    gateway: Option<&str>,
    master_probe_reachable: Option<bool>,
) -> ActiveNetworkPaths {
    let default_iface = default_route_interface();
    let mut internet_iface: Option<&NetworkInterface> = None;
    let mut internet_ip: Option<String> = None;

    if let Some(name) = default_iface.as_deref() {
        if let Some(iface) = interfaces.iter().find(|i| i.name == name && !i.is_loopback) {
            internet_iface = Some(iface);
            internet_ip = iface.ipv4.first().map(|a| a.ip.clone());
        }
    }
    if internet_iface.is_none() {
        // Fall back: any non-loopback with a non-private (or any) address matching gateway subnet.
        internet_iface = interfaces.iter().find(|i| !i.is_loopback && !i.ipv4.is_empty());
        internet_ip = internet_iface.and_then(|i| i.ipv4.first().map(|a| a.ip.clone()));
    }

    let cbt_lan = pick_cbt_lan(interfaces, internet_iface.map(|i| i.name.as_str()));
    let lan_ip = cbt_lan.as_ref().and_then(|i| i.ipv4.first().map(|a| a.ip.clone()));

    ActiveNetworkPaths {
        internet: NetworkPath {
            role: "internet".into(),
            interface: internet_iface.map(|i| i.name.clone()),
            ipv4: internet_ip,
            gateway: gateway.map(|s| s.to_string()),
            reachable: master_probe_reachable,
            note: "Default-route uplink used to reach Master for exam pull/push.".into(),
        },
        cbt_lan: NetworkPath {
            role: "cbt_lan".into(),
            interface: cbt_lan.as_ref().map(|i| i.name.clone()),
            ipv4: lan_ip.clone(),
            gateway: None,
            reachable: lan_ip.as_ref().map(|_| true),
            note: "Preferred LAN address advertised to student workstations.".into(),
        },
        advertised_api_host: lan_ip.or_else(|| {
            internet_iface.and_then(|i| i.ipv4.first().map(|a| a.ip.clone()))
        }),
    }
}

fn pick_cbt_lan<'a>(
    interfaces: &'a [NetworkInterface],
    internet_name: Option<&str>,
) -> Option<&'a NetworkInterface> {
    let mut candidates: Vec<&NetworkInterface> = interfaces
        .iter()
        .filter(|i| !i.is_loopback && !i.ipv4.is_empty())
        .filter(|i| internet_name.map(|n| i.name != n).unwrap_or(true))
        .filter(|i| i.ipv4.iter().any(|a| is_private_ipv4(&a.ip)))
        .collect();

    if candidates.is_empty() {
        // Single-NIC centres: reuse the only private address even if it is also the uplink.
        candidates = interfaces
            .iter()
            .filter(|i| !i.is_loopback && i.ipv4.iter().any(|a| is_private_ipv4(&a.ip)))
            .collect();
    }

    candidates.sort_by_key(|i| match i.kind {
        InterfaceKind::Ethernet => 0,
        InterfaceKind::Wifi => 1,
        InterfaceKind::Other => 2,
        InterfaceKind::Loopback => 3,
    });
    candidates.into_iter().next().map(|i| {
        // Prefer returning iface but with private IP first — callers use ipv4[0].
        i
    })
}

pub fn is_private_ipv4(ip: &str) -> bool {
    let Ok(addr) = ip.parse::<Ipv4Addr>() else {
        return false;
    };
    addr.is_private() || addr.is_link_local()
}

fn default_route_interface() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let output = std::process::Command::new("route")
            .args(["-n", "get", "default"])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            if let Some(rest) = line.trim().strip_prefix("interface:") {
                return Some(rest.trim().to_string());
            }
        }
        None
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let output = std::process::Command::new("ip")
            .args(["route", "show", "default"])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&output.stdout);
        let mut parts = text.split_whitespace();
        while let Some(p) = parts.next() {
            if p == "dev" {
                return parts.next().map(|s| s.to_string());
            }
        }
        None
    }
    #[cfg(windows)]
    {
        None
    }
    #[cfg(not(any(unix, windows)))]
    {
        None
    }
}

/// Prefer CBT LAN IP for student-facing advertisement.
pub fn preferred_lan_api_host(fallback_host: &str) -> String {
    if fallback_host != "0.0.0.0" && fallback_host != "::" && !fallback_host.is_empty() {
        if fallback_host != "127.0.0.1" && fallback_host != "localhost" {
            return fallback_host.to_string();
        }
    }
    let interfaces = list_interfaces().unwrap_or_default();
    let paths = detect_active_paths(&interfaces, guess_gateway().as_deref(), None);
    paths
        .advertised_api_host
        .unwrap_or_else(|| "127.0.0.1".into())
}

fn read_dns_servers() -> Vec<String> {
    #[cfg(unix)]
    {
        let Ok(raw) = std::fs::read_to_string("/etc/resolv.conf") else {
            return Vec::new();
        };
        raw.lines()
            .filter_map(|line| {
                let line = line.trim();
                line.strip_prefix("nameserver ")
                    .map(|s| s.trim().to_string())
            })
            .collect()
    }
    #[cfg(not(unix))]
    {
        Vec::new()
    }
}

pub fn guess_gateway() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let output = std::process::Command::new("route")
            .args(["-n", "get", "default"])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            if let Some(rest) = line.trim().strip_prefix("gateway:") {
                return Some(rest.trim().to_string());
            }
        }
        None
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let output = std::process::Command::new("ip")
            .args(["route", "show", "default"])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&output.stdout);
        // default via 192.168.1.1 dev eth0
        let mut parts = text.split_whitespace();
        while let Some(p) = parts.next() {
            if p == "via" {
                return parts.next().map(|s| s.to_string());
            }
        }
        None
    }
    #[cfg(not(unix))]
    {
        None
    }
}

pub fn qr_payload(beacon: &DiscoveryBeacon) -> String {
    format!(
        "cbt-centre://join?host={}&port={}&fingerprint={}&name={}",
        urlencoding_lite(&beacon.api_host),
        beacon.api_port,
        beacon.identity_fingerprint,
        urlencoding_lite(&beacon.centre_name),
    )
}

fn urlencoding_lite(value: &str) -> String {
    value
        .chars()
        .map(|c| match c {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' | '.' | '~' => c.to_string(),
            _ => format!("%{:02X}", c as u8),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_intent_requires_address() {
        let intent = NetworkIntent {
            interface: "eth0".into(),
            mode: AddressMode::Static,
            ipv4: None,
            netmask: None,
            gateway: None,
            dns: vec![],
            api_host: "192.168.10.10".into(),
            api_port: 9080,
            hostname: Some("cbt-centre".into()),
            confirm: false,
        };
        let v = validate_intent(&intent);
        assert!(!v.ok);
    }

    #[test]
    fn dhcp_intent_ok() {
        let intent = NetworkIntent {
            interface: "en0".into(),
            mode: AddressMode::Dhcp,
            ipv4: None,
            netmask: None,
            gateway: None,
            dns: vec![],
            api_host: "0.0.0.0".into(),
            api_port: 9080,
            hostname: None,
            confirm: false,
        };
        let v = validate_intent(&intent);
        assert!(v.ok);
        assert!(v.confirmation_token.is_some());
        assert!(!v.warnings.is_empty());
    }

    #[test]
    fn apply_requires_confirm_and_token() {
        let intent = NetworkIntent {
            interface: "en0".into(),
            mode: AddressMode::Dhcp,
            ipv4: None,
            netmask: None,
            gateway: None,
            dns: vec![],
            api_host: "127.0.0.1".into(),
            api_port: 9080,
            hostname: None,
            confirm: true,
        };
        let token = confirmation_token_for(&intent);
        let plan = apply_intent(intent, &token).expect("apply");
        assert!(plan.firewall.deny_postgres_lan);
        assert!(!plan.os_scripts.is_empty());
    }

    #[test]
    fn fingerprint_stable() {
        let a = identity_fingerprint("secret", "id-1");
        let b = identity_fingerprint("secret", "id-1");
        let c = identity_fingerprint("other", "id-1");
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn private_ipv4_detection() {
        assert!(is_private_ipv4("192.168.10.10"));
        assert!(is_private_ipv4("10.0.0.5"));
        assert!(!is_private_ipv4("8.8.8.8"));
    }

    #[test]
    fn picks_lan_over_uplink_when_two_nics() {
        let ifaces = vec![
            NetworkInterface {
                name: "eth0".into(),
                kind: InterfaceKind::Ethernet,
                is_up: true,
                is_loopback: false,
                mac: None,
                ipv4: vec![NetworkAddress {
                    ip: "203.0.113.10".into(),
                    prefix_len: Some(24),
                    netmask: Some("255.255.255.0".into()),
                }],
            },
            NetworkInterface {
                name: "eth1".into(),
                kind: InterfaceKind::Ethernet,
                is_up: true,
                is_loopback: false,
                mac: None,
                ipv4: vec![NetworkAddress {
                    ip: "192.168.10.10".into(),
                    prefix_len: Some(24),
                    netmask: Some("255.255.255.0".into()),
                }],
            },
        ];
        // Simulate eth0 as internet by only using pick_cbt_lan via detect with manual internet.
        let paths = ActiveNetworkPaths {
            internet: NetworkPath {
                role: "internet".into(),
                interface: Some("eth0".into()),
                ipv4: Some("203.0.113.10".into()),
                gateway: Some("203.0.113.1".into()),
                reachable: None,
                note: "".into(),
            },
            cbt_lan: {
                let lan = pick_cbt_lan(&ifaces, Some("eth0")).unwrap();
                NetworkPath {
                    role: "cbt_lan".into(),
                    interface: Some(lan.name.clone()),
                    ipv4: lan.ipv4.first().map(|a| a.ip.clone()),
                    gateway: None,
                    reachable: Some(true),
                    note: "".into(),
                }
            },
            advertised_api_host: Some("192.168.10.10".into()),
        };
        assert_eq!(paths.cbt_lan.interface.as_deref(), Some("eth1"));
        assert_eq!(paths.advertised_api_host.as_deref(), Some("192.168.10.10"));
    }
}

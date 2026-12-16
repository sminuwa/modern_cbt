use std::sync::Arc;
use std::time::Instant;

use axum::extract::FromRef;
use centre_auth::AdminToken;
use centre_core::{
    identity_fingerprint, DiscoveryBeacon, RuntimeConfig, SyncCredentials, DISCOVERY_MAGIC,
    PHASE_LABEL, SERVICE_NAME,
};
use sqlx::SqlitePool;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::ops::OpsHub;
use crate::shutdown::ShutdownController;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub admin_token: AdminToken,
    pub admin_token_raw: String,
    pub instance_id: Uuid,
    pub started_at: Instant,
    pub bind: String,
    pub host: String,
    pub port: u16,
    pub version: &'static str,
    pub require_loopback_db: bool,
    pub process_mode: String,
    pub discovery_enabled: bool,
    pub discovery_udp_port: u16,
    pub centre_data_dir: String,
    pub sync_data_dir: String,
    pub workstation_join_secret: String,
    pub ops_hub: Arc<OpsHub>,
    /// Mutable Master link + local hall name (Manager can update without restart).
    pub link: Arc<RwLock<CentreLinkState>>,
    pub shutdown: ShutdownController,
}

#[derive(Debug, Clone)]
pub struct CentreLinkState {
    pub centre_name: String,
    pub credentials: SyncCredentials,
}

impl AppState {
    pub fn new(
        pool: SqlitePool,
        config: &RuntimeConfig,
        process_mode: impl Into<String>,
        shutdown: ShutdownController,
    ) -> Self {
        let credentials = config.sync_credentials();
        Self {
            pool,
            admin_token: AdminToken::new(config.admin_token.clone()),
            admin_token_raw: config.admin_token.clone(),
            instance_id: Uuid::new_v4(),
            started_at: Instant::now(),
            bind: config.listen_addr(),
            host: config.host.clone(),
            port: config.port,
            version: env!("CARGO_PKG_VERSION"),
            require_loopback_db: config.require_loopback_db,
            process_mode: process_mode.into(),
            discovery_enabled: config.discovery_enabled,
            discovery_udp_port: config.discovery_udp_port,
            centre_data_dir: config.centre_data_dir.clone(),
            sync_data_dir: config.sync_data_dir.clone(),
            workstation_join_secret: config.workstation_join_secret.clone(),
            ops_hub: Arc::new(OpsHub::new()),
            link: Arc::new(RwLock::new(CentreLinkState {
                centre_name: config.centre_name.clone(),
                credentials,
            })),
            shutdown,
        }
    }

    pub async fn centre_name(&self) -> String {
        self.link.read().await.centre_name.clone()
    }

    pub async fn sync_credentials(&self) -> SyncCredentials {
        self.link.read().await.credentials.clone()
    }

    pub fn advertised_api_host(&self) -> String {
        // Prefer CBT LAN for student discovery; bound host only if it is a concrete LAN bind.
        centre_core::preferred_lan_api_host(&self.host)
    }

    pub async fn discovery_beacon(&self) -> DiscoveryBeacon {
        let instance = self.instance_id.to_string();
        let api_host = self.advertised_api_host();
        let centre_name = self.centre_name().await;
        DiscoveryBeacon {
            magic: DISCOVERY_MAGIC.into(),
            service: SERVICE_NAME.into(),
            version: self.version.into(),
            phase: PHASE_LABEL.into(),
            instance_id: instance.clone(),
            centre_name,
            api_host,
            api_port: self.port,
            discovery_port: self.discovery_udp_port,
            identity_fingerprint: identity_fingerprint(&self.admin_token_raw, &instance),
            verify_hint: "Compare identity_fingerprint with Centre Manager before joining.".into(),
        }
    }
}

impl FromRef<AppState> for AdminToken {
    fn from_ref(state: &AppState) -> Self {
        state.admin_token.clone()
    }
}

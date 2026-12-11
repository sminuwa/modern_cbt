//! UDP LAN discovery responder (Phase 11).

use std::net::SocketAddr;
use std::sync::Arc;

use centre_core::DISCOVERY_PROBE;
use tokio::net::UdpSocket;
use tracing::{info, warn};

use crate::state::AppState;

pub fn spawn(state: AppState) {
    if !state.discovery_enabled {
        info!("UDP discovery disabled");
        return;
    }
    let port = state.discovery_udp_port;
    tokio::spawn(async move {
        if let Err(err) = run_discovery(state, port).await {
            warn!(error = %err, "UDP discovery stopped");
        }
    });
}

async fn run_discovery(state: AppState, port: u16) -> anyhow::Result<()> {
    let bind: SocketAddr = format!("0.0.0.0:{port}").parse()?;
    let socket = UdpSocket::bind(bind).await?;
    socket.set_broadcast(true)?;
    info!(%bind, "UDP discovery listening");

    let state = Arc::new(state);
    let mut buf = [0u8; 2048];
    loop {
        let (n, peer) = socket.recv_from(&mut buf).await?;
        let msg = String::from_utf8_lossy(&buf[..n]);
        let trimmed = msg.trim();
        if trimmed != DISCOVERY_PROBE && !trimmed.starts_with("CBT_DISCOVER") {
            continue;
        }
        let beacon = state.discovery_beacon().await;
        let payload = serde_json::to_vec(&beacon)?;
        if let Err(err) = socket.send_to(&payload, peer).await {
            warn!(%peer, error = %err, "failed to answer discovery probe");
        }
    }
}

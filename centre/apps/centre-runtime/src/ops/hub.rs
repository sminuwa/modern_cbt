use serde_json::Value;
use tokio::sync::broadcast;

#[derive(Clone)]
pub struct OpsHub {
    tx: broadcast::Sender<Value>,
}

impl OpsHub {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(256);
        Self { tx }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Value> {
        self.tx.subscribe()
    }

    pub fn publish(&self, event: Value) {
        let _ = self.tx.send(event);
    }
}

impl Default for OpsHub {
    fn default() -> Self {
        Self::new()
    }
}

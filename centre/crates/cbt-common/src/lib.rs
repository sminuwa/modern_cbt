//! Shared types and utilities for the CBT platform Rust components.
//! Contract shapes align with `shared/schemas/v1`.

pub mod error;
pub mod package;
pub mod sync;

use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

/// Distributed identity type used across Centre Runtime and Candidate Client.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntityId(pub Uuid);

impl EntityId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn to_json(&self) -> serde_json::Value {
        json!({ "id": self.0 })
    }
}

impl Default for EntityId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for EntityId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_unique_ids() {
        let a = EntityId::new();
        let b = EntityId::new();
        assert_ne!(a.0, b.0);
    }
}

//! Ed25519 package signing — PHP `PackageSigner` parity.

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use ed25519_dalek::{Signer, SigningKey, Verifier, VerifyingKey};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub fn key_id() -> &'static str {
    "master-ed25519-v1"
}

fn secret_key() -> SigningKey {
    let app_key = std::env::var("APP_KEY").unwrap_or_default();
    let mut hasher = Sha256::new();
    hasher.update(app_key.as_bytes());
    hasher.update(b"|cbt-package-signer");
    let seed: [u8; 32] = hasher.finalize().into();
    SigningKey::from_bytes(&seed)
}

/// Public verifying key for centres (never expose APP_KEY).
pub fn public_key_b64() -> String {
    B64.encode(secret_key().verifying_key().as_bytes())
}

pub fn public_key_info() -> Value {
    json!({
        "key_id": key_id(),
        "algorithm": "ed25519",
        "public_key_b64": public_key_b64(),
    })
}

pub fn sign(package_id: &str, version: &str, content_sha256: &str) -> Value {
    let message = format!("{content_sha256}|{package_id}|{version}");
    let key = secret_key();
    let signature = key.sign(message.as_bytes());
    json!({
        "package_id": package_id,
        "algorithm": "ed25519",
        "key_id": key_id(),
        "signature": B64.encode(signature.to_bytes()),
        "signed_at": laravel::now().to_string(),
        "content_sha256": content_sha256,
    })
}

pub fn verify(signature: &Value, package_id: &str, version: &str, content_sha256: &str) -> bool {
    if signature.get("algorithm").and_then(|v| v.as_str()) != Some("ed25519") {
        return false;
    }
    let Some(sig_b64) = signature.get("signature").and_then(|v| v.as_str()) else {
        return false;
    };
    let Ok(sig_bytes) = B64.decode(sig_b64) else {
        return false;
    };
    let Ok(sig_arr): Result<[u8; 64], _> = sig_bytes.try_into() else {
        return false;
    };
    let message = format!("{content_sha256}|{package_id}|{version}");
    let verifying: VerifyingKey = secret_key().verifying_key();
    verifying
        .verify(
            message.as_bytes(),
            &ed25519_dalek::Signature::from_bytes(&sig_arr),
        )
        .is_ok()
}

pub fn content_sha256(canonical_json: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(canonical_json.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Stable JSON for hashing: object keys sorted recursively (jsonb-safe).
pub fn canonical_json(value: &Value) -> String {
    serde_json::to_string(&sort_value(value.clone())).unwrap_or_else(|_| "null".into())
}

fn sort_value(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<String> = map.keys().cloned().collect();
            keys.sort();
            let mut out = serde_json::Map::with_capacity(map.len());
            for key in keys {
                if let Some(v) = map.get(&key) {
                    out.insert(key, sort_value(v.clone()));
                }
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(sort_value).collect()),
        other => other,
    }
}

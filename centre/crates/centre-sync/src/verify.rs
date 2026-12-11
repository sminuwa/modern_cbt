use anyhow::{bail, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use cbt_common::package::{PackageSignature, SignatureAlgorithm};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SigningKeyInfo {
    pub key_id: String,
    pub algorithm: String,
    pub public_key_b64: String,
}

pub fn content_sha256_str(canonical: &str) -> String {
    content_sha256_bytes(canonical.as_bytes())
}

pub fn content_sha256_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

/// Stable JSON for hashing: object keys sorted recursively (matches Master / jsonb).
pub fn canonical_json(value: &serde_json::Value) -> String {
    serde_json::to_string(&sort_value(value.clone())).unwrap_or_else(|_| "null".into())
}

fn sort_value(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => {
            let mut keys: Vec<String> = map.keys().cloned().collect();
            keys.sort();
            let mut out = serde_json::Map::with_capacity(map.len());
            for key in keys {
                if let Some(v) = map.get(&key) {
                    out.insert(key, sort_value(v.clone()));
                }
            }
            serde_json::Value::Object(out)
        }
        serde_json::Value::Array(items) => {
            serde_json::Value::Array(items.into_iter().map(sort_value).collect())
        }
        other => other,
    }
}

pub fn verify_ed25519(
    public_key_b64: &str,
    package_id: &str,
    version: &str,
    content_sha256: &str,
    signature_b64: &str,
) -> Result<bool> {
    let pk_bytes = B64
        .decode(public_key_b64)
        .map_err(|e| anyhow::anyhow!("invalid public key: {e}"))?;
    let pk_arr: [u8; 32] = pk_bytes
        .try_into()
        .map_err(|_| anyhow::anyhow!("public key must be 32 bytes"))?;
    let verifying = VerifyingKey::from_bytes(&pk_arr)
        .map_err(|e| anyhow::anyhow!("bad verifying key: {e}"))?;

    let sig_bytes = B64
        .decode(signature_b64)
        .map_err(|e| anyhow::anyhow!("invalid signature: {e}"))?;
    let sig_arr: [u8; 64] = sig_bytes
        .try_into()
        .map_err(|_| anyhow::anyhow!("signature must be 64 bytes"))?;
    let signature = Signature::from_bytes(&sig_arr);

    let message = format!("{content_sha256}|{package_id}|{version}");
    Ok(verifying.verify(message.as_bytes(), &signature).is_ok())
}

pub fn verify_package(
    key: &SigningKeyInfo,
    package_id: &str,
    version: &str,
    content_sha256: &str,
    signature: &PackageSignature,
    payload_bytes: &[u8],
) -> Result<()> {
    let actual = content_sha256_bytes(payload_bytes);
    if actual != content_sha256 {
        bail!("content SHA-256 mismatch: expected {content_sha256}, got {actual}");
    }
    if let Some(sig_sha) = &signature.content_sha256 {
        if sig_sha != content_sha256 {
            bail!("signature content_sha256 does not match package");
        }
    }
    if signature.algorithm != SignatureAlgorithm::Ed25519 {
        bail!("unsupported signature algorithm");
    }
    if signature.key_id != key.key_id {
        bail!(
            "key_id mismatch: package={}, known={}",
            signature.key_id,
            key.key_id
        );
    }
    if !verify_ed25519(
        &key.public_key_b64,
        package_id,
        version,
        content_sha256,
        &signature.signature,
    )? {
        bail!("Ed25519 signature verification failed");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    #[test]
    fn roundtrip_sign_verify() {
        let seed = [7u8; 32];
        let signing = SigningKey::from_bytes(&seed);
        let verifying = signing.verifying_key();
        let package_id = "pkg-1";
        let version = "1.0.0";
        let content = r#"{"ok":true}"#;
        let sha = content_sha256_str(content);
        let message = format!("{sha}|{package_id}|{version}");
        let sig = signing.sign(message.as_bytes());
        let key = SigningKeyInfo {
            key_id: "test".into(),
            algorithm: "ed25519".into(),
            public_key_b64: B64.encode(verifying.as_bytes()),
        };
        assert!(verify_ed25519(
            &key.public_key_b64,
            package_id,
            version,
            &sha,
            &B64.encode(sig.to_bytes()),
        )
        .unwrap());
    }

    #[test]
    fn rejects_tampered_payload() {
        let seed = [9u8; 32];
        let signing = SigningKey::from_bytes(&seed);
        let verifying = signing.verifying_key();
        let package_id = "pkg-2";
        let version = "1.0.0";
        let content = b"good";
        let sha = content_sha256_bytes(content);
        let message = format!("{sha}|{package_id}|{version}");
        let sig = signing.sign(message.as_bytes());
        let key = SigningKeyInfo {
            key_id: "test".into(),
            algorithm: "ed25519".into(),
            public_key_b64: B64.encode(verifying.as_bytes()),
        };
        let signature = PackageSignature {
            package_id: uuid::Uuid::nil(),
            algorithm: SignatureAlgorithm::Ed25519,
            key_id: "test".into(),
            signature: B64.encode(sig.to_bytes()),
            signed_at: "now".into(),
            content_sha256: Some(sha.clone()),
        };
        let err = verify_package(&key, package_id, version, &sha, &signature, b"bad");
        assert!(err.is_err());
    }
}

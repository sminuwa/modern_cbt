//! Exam packages are sealed on disk so a copied `sync/packages` folder is not readable JSON.
//!
//! The file format is `CBTPKG1\\0` + 12-byte nonce + AES-256-GCM ciphertext (tag included).
//! Hashing and signature checks stay on the plaintext. The process key is installed once at
//! startup; callers never pass it through every read.

use anyhow::{anyhow, Context, Result};
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use aes_gcm::aead::{Aead, KeyInit, OsRng};
use aes_gcm::{AeadCore, Aes256Gcm, Nonce};

const MAGIC: &[u8; 8] = b"CBTPKG1\0";
const NONCE_LEN: usize = 12;

static PACKAGE_KEY: OnceLock<[u8; 32]> = OnceLock::new();

pub fn set_package_key(key: [u8; 32]) {
    let _ = PACKAGE_KEY.set(key);
}

pub fn is_sealed(bytes: &[u8]) -> bool {
    bytes.len() > MAGIC.len() + NONCE_LEN && bytes.starts_with(MAGIC)
}

pub fn seal(key: &[u8; 32], plaintext: &[u8]) -> Result<Vec<u8>> {
    let cipher = Aes256Gcm::new_from_slice(key).context("package key length")?;
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let ciphertext = cipher
        .encrypt(&nonce, plaintext)
        .map_err(|_| anyhow!("failed to seal exam package"))?;
    let mut out = Vec::with_capacity(MAGIC.len() + NONCE_LEN + ciphertext.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

pub fn open_with_key(key: &[u8; 32], bytes: &[u8]) -> Result<Vec<u8>> {
    if !is_sealed(bytes) {
        return Err(anyhow!("exam package is not sealed"));
    }
    let nonce_bytes = &bytes[MAGIC.len()..MAGIC.len() + NONCE_LEN];
    let ciphertext = &bytes[MAGIC.len() + NONCE_LEN..];
    let cipher = Aes256Gcm::new_from_slice(key).context("package key length")?;
    let nonce = Nonce::from_slice(nonce_bytes);
    cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| anyhow!("exam package could not be opened with this centre key"))
}

/// Read a package file. Legacy plaintext JSON is returned as-is so older centres can boot
/// before migration rewrites them.
pub fn read_package_file(path: &Path) -> Result<Vec<u8>> {
    let bytes = fs::read(path).with_context(|| format!("read package {}", path.display()))?;
    if !is_sealed(&bytes) {
        return Ok(bytes);
    }
    let key = PACKAGE_KEY
        .get()
        .context("sealed exam package found but the centre package key is not loaded")?;
    open_with_key(key, &bytes)
}

pub fn read_package_json(path: &Path) -> Result<serde_json::Value> {
    let plain = read_package_file(path)?;
    serde_json::from_slice(&plain).context("parse exam package JSON")
}

/// Write plaintext, sealing it when a key is installed. Returns after the file is durable.
pub fn write_package_file(path: &Path, plaintext: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let bytes = match PACKAGE_KEY.get() {
        Some(key) => seal(key, plaintext)?,
        None => plaintext.to_vec(),
    };
    let tmp = path.with_extension("json.writing");
    fs::write(&tmp, &bytes).with_context(|| format!("write {}", tmp.display()))?;
    replace_file(&tmp, path)
}

/// `std::fs::rename` replaces the destination on Unix and fails on Windows when it exists.
fn replace_file(from: &Path, to: &Path) -> Result<()> {
    match fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(_) if cfg!(windows) && to.exists() => {
            let backup = to.with_extension("json.previous");
            let _ = fs::remove_file(&backup);
            fs::rename(to, &backup)
                .with_context(|| format!("move {} aside before replace", to.display()))?;
            if let Err(rename_err) = fs::rename(from, to) {
                let _ = fs::rename(&backup, to);
                return Err(rename_err).with_context(|| format!("rename into {}", to.display()));
            }
            let _ = fs::remove_file(&backup);
            Ok(())
        }
        Err(err) => Err(err).with_context(|| format!("rename into {}", to.display())),
    }
}

/// Rewrite leftover plaintext `*.json` packages in place. Already sealed files are skipped.
pub fn migrate_plaintext_packages(packages_dir: &Path) -> Result<u32> {
    if PACKAGE_KEY.get().is_none() || !packages_dir.is_dir() {
        return Ok(0);
    }
    let mut migrated = 0u32;
    for entry in fs::read_dir(packages_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let bytes = fs::read(&path)?;
        if is_sealed(&bytes) {
            continue;
        }
        if serde_json::from_slice::<serde_json::Value>(&bytes).is_err() {
            continue;
        }
        write_package_file(&path, &bytes)?;
        migrated += 1;
    }
    // Interrupted downloads used to leave a readable *.part next to the paper.
    for entry in fs::read_dir(packages_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("part") {
            continue;
        }
        let bytes = fs::read(&path)?;
        if serde_json::from_slice::<serde_json::Value>(&bytes).is_err() {
            continue;
        }
        let final_path = path.with_extension("json");
        if !final_path.is_file() {
            write_package_file(&final_path, &bytes)?;
            migrated += 1;
        }
        let _ = fs::remove_file(&path);
    }
    Ok(migrated)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn seal_roundtrip_and_not_plaintext() {
        let key = [7u8; 32];
        let plain = br#"{"title":"Biology","items":[{"prompt":"Q1"}]}"#;
        let sealed = seal(&key, plain).unwrap();
        assert!(is_sealed(&sealed));
        assert!(!sealed.windows(plain.len()).any(|w| w == plain));
        assert_eq!(open_with_key(&key, &sealed).unwrap(), plain);
        assert!(open_with_key(&[9u8; 32], &sealed).is_err());
    }

    #[test]
    fn migrate_rewrites_plaintext_json_only() {
        let dir = tempdir().unwrap();
        let packages = dir.path().join("packages");
        fs::create_dir_all(&packages).unwrap();
        let paper = packages.join("exam-1.json");
        fs::write(&paper, br#"{"title":"Math"}"#).unwrap();
        fs::write(packages.join("note.txt"), b"ignore").unwrap();
        fs::write(packages.join("exam-2.part"), br#"{"title":"Part"}"#).unwrap();

        set_package_key([3u8; 32]);
        let n = migrate_plaintext_packages(&packages).unwrap();
        assert_eq!(n, 2);
        assert!(!packages.join("exam-2.part").exists());
        assert_eq!(
            read_package_json(&packages.join("exam-2.json")).unwrap()["title"],
            "Part"
        );
        let stored = fs::read(&paper).unwrap();
        assert!(is_sealed(&stored));
        let value = read_package_json(&paper).unwrap();
        assert_eq!(value["title"], "Math");
        assert_eq!(migrate_plaintext_packages(&packages).unwrap(), 0);
    }

    #[test]
    fn write_replaces_existing_package() {
        let dir = tempdir().unwrap();
        let paper = dir.path().join("exam-1.json");
        write_package_file(&paper, br#"{"title":"Old"}"#).unwrap();
        write_package_file(&paper, br#"{"title":"New"}"#).unwrap();
        assert!(!paper.with_extension("json.writing").exists());
        let value = read_package_json(&paper).unwrap();
        assert_eq!(value["title"], "New");
    }
}

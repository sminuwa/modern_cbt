//! Machine-local key for sealed exam packages.
//!
//! Windows stores it with DPAPI (`CRYPTPROTECT_LOCAL_MACHINE`) so Centre Manager and the
//! `CBTCentreRuntime` service can both open it, and a copied key file does not decrypt on
//! another PC. Other platforms keep a 0600 key file for development.

use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

const KEY_LEN: usize = 32;
const FILE_NAME: &str = "package.key";

pub fn load_or_create(centre_data_dir: &Path) -> Result<[u8; 32]> {
    fs::create_dir_all(centre_data_dir)
        .with_context(|| format!("create {}", centre_data_dir.display()))?;
    let path = centre_data_dir.join(FILE_NAME);
    if path.is_file() {
        return read_key(&path);
    }
    let key = random_key()?;
    write_key(&path, &key)?;
    Ok(key)
}

fn random_key() -> Result<[u8; 32]> {
    let mut key = [0u8; KEY_LEN];
    getrandom::getrandom(&mut key).map_err(|err| anyhow::anyhow!("generate package key: {err}"))?;
    Ok(key)
}

fn read_key(path: &Path) -> Result<[u8; 32]> {
    let stored = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    let raw = unprotect(&stored)?;
    let key: [u8; 32] = raw
        .as_slice()
        .try_into()
        .map_err(|_| anyhow::anyhow!("package key must be 32 bytes"))?;
    Ok(key)
}

fn write_key(path: &Path, key: &[u8; 32]) -> Result<()> {
    let stored = protect(key)?;
    let tmp = path.with_extension("key.writing");
    write_private(&tmp, &stored)?;
    fs::rename(&tmp, path).with_context(|| format!("rename {}", path.display()))?;
    Ok(())
}

#[cfg(unix)]
fn write_private(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut file = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .mode(0o600)
        .open(path)
        .with_context(|| format!("create {}", path.display()))?;
    file.write_all(bytes)?;
    Ok(())
}

#[cfg(not(unix))]
fn write_private(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::write(path, bytes).with_context(|| format!("create {}", path.display()))?;
    Ok(())
}

#[cfg(windows)]
fn protect(key: &[u8]) -> Result<Vec<u8>> {
    dpapi(key, true)
}

#[cfg(windows)]
fn unprotect(stored: &[u8]) -> Result<Vec<u8>> {
    dpapi(stored, false)
}

#[cfg(not(windows))]
fn protect(key: &[u8]) -> Result<Vec<u8>> {
    Ok(key.to_vec())
}

#[cfg(not(windows))]
fn unprotect(stored: &[u8]) -> Result<Vec<u8>> {
    Ok(stored.to_vec())
}

#[cfg(windows)]
fn dpapi(input: &[u8], encrypt: bool) -> Result<Vec<u8>> {
    use std::ptr;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_LOCAL_MACHINE,
        CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    let input_blob = CRYPT_INTEGER_BLOB {
        cbData: input.len() as u32,
        pbData: input.as_ptr() as *mut u8,
    };
    let mut output_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };
    // CryptProtectData's reserved and prompt arguments are `*const`.
    // Unprotect does not take CRYPTPROTECT_LOCAL_MACHINE; the blob already records it.
    let ok = unsafe {
        if encrypt {
            CryptProtectData(
                &input_blob,
                ptr::null(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN | CRYPTPROTECT_LOCAL_MACHINE,
                &mut output_blob,
            )
        } else {
            CryptUnprotectData(
                &input_blob,
                ptr::null_mut(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output_blob,
            )
        }
    };
    if ok == 0 || output_blob.pbData.is_null() || output_blob.cbData == 0 {
        if !output_blob.pbData.is_null() {
            unsafe {
                LocalFree(output_blob.pbData as *mut std::ffi::c_void);
            }
        }
        return Err(anyhow::anyhow!(
            "Windows DPAPI failed while {} the exam package key",
            if encrypt { "protecting" } else { "opening" }
        ));
    }
    let out = unsafe {
        std::slice::from_raw_parts(output_blob.pbData, output_blob.cbData as usize).to_vec()
    };
    unsafe {
        LocalFree(output_blob.pbData as *mut std::ffi::c_void);
    }
    Ok(out)
}

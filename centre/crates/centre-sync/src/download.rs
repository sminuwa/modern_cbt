use anyhow::{Context, Result};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

pub fn package_part_path(sync_dir: &Path, package_id: &str) -> PathBuf {
    sync_dir.join("packages").join(format!("{package_id}.part"))
}

pub fn package_final_path(sync_dir: &Path, package_id: &str) -> PathBuf {
    sync_dir.join("packages").join(format!("{package_id}.json"))
}

pub fn resume_offset(part_path: &Path) -> u64 {
    fs::metadata(part_path).map(|m| m.len()).unwrap_or(0)
}

pub fn write_chunk(part_path: &Path, offset: u64, chunk: &[u8]) -> Result<u64> {
    if let Some(parent) = part_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .open(part_path)
        .with_context(|| format!("open {}", part_path.display()))?;
    file.seek(SeekFrom::Start(offset))?;
    file.write_all(chunk)?;
    let new_len = offset + chunk.len() as u64;
    file.set_len(new_len)?;
    Ok(new_len)
}

pub fn finalize_part(part_path: &Path, final_path: &Path) -> Result<Vec<u8>> {
    let mut file = File::open(part_path)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    if let Some(parent) = final_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(final_path, &bytes)?;
    let _ = fs::remove_file(part_path);
    Ok(bytes)
}

#[allow(dead_code)]
pub fn read_package_bytes(sync_dir: &Path, package_id: &str) -> Result<Option<Vec<u8>>> {
    let path = package_final_path(sync_dir, package_id);
    if !path.exists() {
        return Ok(None);
    }
    Ok(Some(fs::read(path)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn resume_from_offset() {
        let dir = tempdir().unwrap();
        let part = package_part_path(dir.path(), "abc");
        assert_eq!(resume_offset(&part), 0);
        write_chunk(&part, 0, b"hello ").unwrap();
        assert_eq!(resume_offset(&part), 6);
        write_chunk(&part, 6, b"world").unwrap();
        assert_eq!(resume_offset(&part), 11);
        let final_path = package_final_path(dir.path(), "abc");
        let bytes = finalize_part(&part, &final_path).unwrap();
        assert_eq!(bytes, b"hello world");
        assert!(!part.exists());
        assert!(final_path.exists());
    }
}

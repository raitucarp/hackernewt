use std::fs;
use std::path::PathBuf;

use sha2::{Digest, Sha256};

use crate::error::Result;

/// Kinds of cached files; each gets its own folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    Avatar,
    Preview,
}

impl MediaKind {
    pub fn dir(self) -> &'static str {
        match self {
            MediaKind::Avatar => "avatars",
            MediaKind::Preview => "previews",
        }
    }
}

/// Content-addressed file cache for images.
#[derive(Debug, Clone)]
pub struct MediaCache {
    root: PathBuf,
}

impl MediaCache {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn root(&self) -> &PathBuf {
        &self.root
    }

    /// Deterministic path for `key` (usually the source URL).
    pub fn path_for(&self, kind: MediaKind, key: &str) -> PathBuf {
        let digest = hex::encode(Sha256::digest(key.as_bytes()));
        self.root.join(kind.dir()).join(&digest[..2]).join(format!("{}.img", &digest[2..32]))
    }

    /// Path of a non-empty cached file.
    pub fn get(&self, kind: MediaKind, key: &str) -> Option<PathBuf> {
        let path = self.path_for(kind, key);
        let meta = fs::metadata(&path).ok()?;
        (meta.len() > 0).then_some(path)
    }

    /// Store bytes atomically (write a temp file, then rename).
    pub fn put(&self, kind: MediaKind, key: &str, bytes: &[u8]) -> Result<PathBuf> {
        let path = self.path_for(kind, key);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension(format!("tmp{}", std::process::id()));
        fs::write(&tmp, bytes)?;
        fs::rename(&tmp, &path)?;
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let media = MediaCache::new(dir.path().to_path_buf());
        assert!(media.get(MediaKind::Avatar, "pg").is_none());
        let path = media.put(MediaKind::Avatar, "pg", b"png").unwrap();
        assert_eq!(media.get(MediaKind::Avatar, "pg"), Some(path));
    }
}

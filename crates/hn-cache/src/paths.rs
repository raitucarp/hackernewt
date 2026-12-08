use std::path::{Path, PathBuf};

use directories::ProjectDirs;

/// Environment variable that moves every file under one folder.
pub const HOME_VAR: &str = "HACKERNEWT_HOME";

/// Where HackerNewt keeps its files.
///
/// * Windows: `%LOCALAPPDATA%\HackerNewt\HackerNewt\{data,cache}`
/// * macOS: `~/Library/Application Support/dev.HackerNewt.HackerNewt` and `~/Library/Caches/…`
/// * Linux: `$XDG_DATA_HOME/hackernewt`, `$XDG_CACHE_HOME/hackernewt`
///
/// `HACKERNEWT_HOME`, when set, puts both under that folder instead
/// (`data/` and `cache/`): a portable copy, or a test run that leaves your
/// own data alone. Falls back to the system temporary folder when no home
/// is known.
#[derive(Debug, Clone)]
pub struct AppPaths {
    pub data: PathBuf,
    pub cache: PathBuf,
}

impl AppPaths {
    pub fn resolve() -> Self {
        if let Some(root) = std::env::var_os(HOME_VAR).filter(|v| !v.is_empty()) {
            return Self::under(Path::new(&root));
        }
        match ProjectDirs::from("dev", "HackerNewt", "HackerNewt") {
            Some(dirs) => Self { data: dirs.data_local_dir().to_path_buf(), cache: dirs.cache_dir().to_path_buf() },
            None => Self::under(&std::env::temp_dir().join("hackernewt")),
        }
    }

    /// All paths below one root (tests, portable mode).
    pub fn under(root: &Path) -> Self {
        Self { data: root.join("data"), cache: root.join("cache") }
    }

    pub fn database(&self) -> PathBuf {
        self.data.join("hackernewt.redb")
    }

    /// User theme files (`*.json`), editable like an IDE's themes folder.
    pub fn themes(&self) -> PathBuf {
        self.data.join("themes")
    }

    /// The app's log files: this session's and the one before.
    pub fn logs(&self) -> PathBuf {
        self.data.join("logs")
    }

    pub fn media(&self) -> PathBuf {
        self.cache.join("media")
    }

    pub fn ensure(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.data)?;
        std::fs::create_dir_all(self.media())
    }
}

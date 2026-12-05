//! One-time upgrade of databases written by HackerNewt 0.1, which used
//! redb 2 and its file format v2. redb 3 and later cannot open that format
//! at all (`DatabaseError::UpgradeRequired`), and the file holds things
//! that belong to the user: settings, saved jobs, reading history and the
//! sign-in. So instead of starting over, the file is converted in place
//! with redb 2.6's own `Database::upgrade()`.
//!
//! The table encodings did not change for what is stored here (`u64` and
//! `&str` keys, `&[u8]` and `i64` values; no tuples or `Option`s), so once
//! the file format is current, redb 5 reads every table as it was.
//!
//! The original is copied to `<file>.v2-backup` first and removed once the
//! upgrade succeeds. If it fails, [`CacheStore::open`](crate::CacheStore::open)
//! sets the old file aside as `<file>.v2.bad` and starts a fresh cache, so
//! the app still opens.

use std::io;
use std::path::{Path, PathBuf};

fn backup_of(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".v2-backup");
    PathBuf::from(name)
}

/// Where a file that could not be upgraded is kept.
pub(crate) fn set_aside(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".v2.bad");
    PathBuf::from(name)
}

/// Convert the redb 2 database at `path` to the current file format.
pub(crate) fn upgrade_v2(path: &Path) -> io::Result<()> {
    let backup = backup_of(path);
    std::fs::copy(path, &backup)?;
    // redb 2 panics on some damaged files instead of returning an error; a
    // panic here would stop the app from starting, so it counts as failure.
    let upgraded = std::panic::catch_unwind(|| redb2::Database::open(path).map_err(io::Error::other).and_then(|mut db| db.upgrade().map_err(io::Error::other)))
        .unwrap_or_else(|_| Err(io::Error::other("redb 2 panicked while reading the file")));
    match upgraded {
        Ok(_) => {
            let _ = std::fs::remove_file(&backup);
            log::info!("upgraded {} from the redb 2 file format", path.display());
            Ok(())
        }
        Err(err) => {
            // Put the untouched original back, whatever the upgrade left.
            let _ = std::fs::rename(&backup, path);
            Err(err)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CacheStore;

    const SETTINGS: redb2::TableDefinition<&str, &[u8]> = redb2::TableDefinition::new("settings");
    const SAVED_JOBS: redb2::TableDefinition<u64, i64> = redb2::TableDefinition::new("saved_jobs");

    /// A database as HackerNewt 0.1 left it: written by redb 2, format v2.
    fn write_v2(path: &Path) {
        let db = redb2::Database::create(path).unwrap();
        let tx = db.begin_write().unwrap();
        {
            tx.open_table(SETTINGS).unwrap().insert("theme", br#""paper""#.as_slice()).unwrap();
            tx.open_table(SAVED_JOBS).unwrap().insert(42, 1_700_000_000).unwrap();
        }
        tx.commit().unwrap();
    }

    #[test]
    fn opens_a_database_written_by_hackernewt_0_1() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hackernewt.redb");
        write_v2(&path);
        assert!(matches!(redb::Database::create(&path), Err(redb::DatabaseError::UpgradeRequired(_))), "fixture should be in the old format");

        let store = CacheStore::open(&path).unwrap();
        assert_eq!(store.setting::<String>("theme").as_deref(), Some("paper"));
        assert_eq!(store.saved_jobs(), vec![42]);
        assert!(!backup_of(&path).exists(), "backup is removed after a successful upgrade");
        assert!(!set_aside(&path).exists());
    }

    #[test]
    fn an_unreadable_file_is_set_aside_not_lost() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hackernewt.redb");
        write_v2(&path);
        // Damage the file past its header, so redb 5 still asks for an
        // upgrade but redb 2 cannot carry it out.
        let mut bytes = std::fs::read(&path).unwrap();
        let len = bytes.len();
        bytes[len / 2..].fill(0xAB);
        std::fs::write(&path, &bytes).unwrap();

        let store = CacheStore::open(&path).unwrap();
        assert_eq!(store.saved_jobs(), Vec::<u64>::new(), "a fresh cache");
        assert!(set_aside(&path).exists(), "the old file is kept for recovery");
    }
}

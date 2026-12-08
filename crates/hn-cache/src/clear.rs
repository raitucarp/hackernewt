//! Emptying what was fetched from the network, while keeping what belongs
//! to the user (settings, saved jobs, reading history, saved threads and
//! their articles). Score history goes too: it only describes stories
//! that were fetched.

use std::fs;
use std::path::Path;

use crate::error::Result;
use crate::media::MediaCache;
use crate::store::CacheStore;
use crate::tables::{HISTORY, ITEMS, LISTS, PREVIEWS, USERS};

impl CacheStore {
    /// Saved items' threads are put back (see [`CacheStore::kept_tree`]).
    pub fn clear_fetched(&self) -> Result<()> {
        let kept: Vec<_> = self.kept_tree()?.into_iter().collect();
        let kept = self.items(&kept);
        let tx = self.db().begin_write()?;
        tx.delete_table(ITEMS)?;
        tx.delete_table(USERS)?;
        tx.delete_table(LISTS)?;
        tx.delete_table(PREVIEWS)?;
        tx.delete_table(HISTORY)?;
        tx.open_table(ITEMS)?;
        tx.open_table(USERS)?;
        tx.open_table(LISTS)?;
        tx.open_table(PREVIEWS)?;
        tx.open_table(HISTORY)?;
        tx.commit()?;
        self.put_items(&kept)
    }
}

/// Total size of the files under `dir`, in bytes.
pub fn dir_size(dir: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(dir) else { return 0 };
    entries
        .flatten()
        .map(|entry| match entry.metadata() {
            Ok(meta) if meta.is_dir() => dir_size(&entry.path()),
            Ok(meta) => meta.len(),
            Err(_) => 0,
        })
        .sum()
}

impl MediaCache {
    /// Delete every cached avatar and image.
    pub fn clear(&self) -> std::io::Result<()> {
        if self.root().exists() {
            fs::remove_dir_all(self.root())?;
        }
        fs::create_dir_all(self.root())
    }
}

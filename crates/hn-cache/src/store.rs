use std::path::Path;
use std::sync::Arc;

use hn_api::opengraph::LinkPreview;
use hn_api::{Item, ItemId, StoryList, User};
use redb::{Database, ReadableDatabase, ReadableTable, TableDefinition};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::entry::{Stamped, now};
use crate::error::Result;
use crate::migrate;
use crate::tables::{ARTICLES, HISTORY, ITEMS, KEPT, LISTS, PREVIEWS, READS, SAVED_JOBS, SETTINGS, USERS};

/// Structured cache. Cheap to clone; safe to share across threads.
#[derive(Clone)]
pub struct CacheStore {
    db: Arc<Database>,
}

impl CacheStore {
    /// Open (or create) the database file and make sure all tables exist.
    /// A file from HackerNewt 0.1 (redb 2) is upgraded first; one that cannot
    /// be is set aside and a fresh cache started (see [`crate::migrate`]).
    pub fn open(path: &Path) -> Result<Self> {
        let db = match Database::create(path) {
            Err(redb::DatabaseError::UpgradeRequired(_)) => {
                if let Err(err) = migrate::upgrade_v2(path) {
                    let aside = migrate::set_aside(path);
                    log::warn!("could not upgrade {} ({err}); starting a new cache, old file kept as {}", path.display(), aside.display());
                    std::fs::rename(path, &aside)?;
                }
                Database::create(path)?
            }
            other => other?,
        };
        let tx = db.begin_write()?;
        tx.open_table(ITEMS)?;
        tx.open_table(USERS)?;
        tx.open_table(LISTS)?;
        tx.open_table(PREVIEWS)?;
        tx.open_table(SETTINGS)?;
        tx.open_table(SAVED_JOBS)?;
        tx.open_table(READS)?;
        tx.open_table(HISTORY)?;
        tx.open_table(ARTICLES)?;
        tx.open_table(KEPT)?;
        tx.commit()?;
        Ok(Self { db: Arc::new(db) })
    }

    pub(crate) fn db(&self) -> &Database {
        &self.db
    }

    // ---- items -----------------------------------------------------------

    pub fn item(&self, id: ItemId) -> Option<Stamped<Item>> {
        self.read_u64(ITEMS, id)
    }

    /// Cached items among `ids`, in the order of `ids`.
    pub fn items(&self, ids: &[ItemId]) -> Vec<Item> {
        ids.iter().filter_map(|id| self.item(*id)).map(|s| s.value).collect()
    }

    pub fn put_items(&self, items: &[Item]) -> Result<()> {
        let tx = self.db.begin_write()?;
        {
            let mut table = tx.open_table(ITEMS)?;
            for item in items {
                let bytes = serde_json::to_vec(&Stamped::new(item))?;
                table.insert(item.id, bytes.as_slice())?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    // ---- users, lists, previews -----------------------------------------

    pub fn user(&self, name: &str) -> Option<Stamped<User>> {
        self.read_str(USERS, name)
    }

    pub fn put_user(&self, user: &User) -> Result<()> {
        self.write_str(USERS, &user.id, &Stamped::new(user))
    }

    pub fn list(&self, list: StoryList) -> Option<Stamped<Vec<ItemId>>> {
        self.read_str(LISTS, list.key())
    }

    pub fn put_list(&self, list: StoryList, ids: &[ItemId]) -> Result<()> {
        self.write_str(LISTS, list.key(), &Stamped::new(ids))
    }

    pub fn preview(&self, url: &str) -> Option<Stamped<LinkPreview>> {
        self.read_str(PREVIEWS, url)
    }

    pub fn put_preview(&self, preview: &LinkPreview) -> Result<()> {
        self.write_str(PREVIEWS, &preview.url, &Stamped::new(preview))
    }

    // ---- settings & saved jobs --------------------------------------------

    pub fn setting<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
        self.read_str(SETTINGS, name)
    }

    pub fn set_setting<T: Serialize>(&self, name: &str, value: &T) -> Result<()> {
        self.write_str(SETTINGS, name, value)
    }

    /// Saved job ids, most recently saved first.
    pub fn saved_jobs(&self) -> Vec<ItemId> {
        let read = || -> Result<Vec<(ItemId, i64)>> {
            let tx = self.db.begin_read()?;
            let table = tx.open_table(SAVED_JOBS)?;
            let mut out = Vec::new();
            for row in table.iter()? {
                let (k, v) = row?;
                out.push((k.value(), v.value()));
            }
            Ok(out)
        };
        let mut rows = read().unwrap_or_default();
        rows.sort_by_key(|(_, at)| -at);
        rows.into_iter().map(|(id, _)| id).collect()
    }

    /// Flip the saved state of a job; returns the new state.
    pub fn toggle_saved_job(&self, id: ItemId) -> Result<bool> {
        let tx = self.db.begin_write()?;
        let saved = {
            let mut table = tx.open_table(SAVED_JOBS)?;
            if table.remove(id)?.is_some() {
                false
            } else {
                table.insert(id, now())?;
                true
            }
        };
        tx.commit()?;
        Ok(saved)
    }

    // ---- JSON helpers -------------------------------------------------------

    fn read_u64<T: DeserializeOwned>(&self, def: TableDefinition<u64, &[u8]>, key: u64) -> Option<T> {
        let read = || -> Result<Option<T>> {
            let tx = self.db.begin_read()?;
            let table = tx.open_table(def)?;
            let Some(guard) = table.get(key)? else { return Ok(None) };
            Ok(Some(serde_json::from_slice(guard.value())?))
        };
        read().unwrap_or_else(|err| {
            log::warn!("cache read failed: {err}");
            None
        })
    }

    fn read_str<T: DeserializeOwned>(&self, def: TableDefinition<&str, &[u8]>, key: &str) -> Option<T> {
        let read = || -> Result<Option<T>> {
            let tx = self.db.begin_read()?;
            let table = tx.open_table(def)?;
            let Some(guard) = table.get(key)? else { return Ok(None) };
            Ok(Some(serde_json::from_slice(guard.value())?))
        };
        read().unwrap_or_else(|err| {
            log::warn!("cache read failed: {err}");
            None
        })
    }

    fn write_str<T: Serialize>(&self, def: TableDefinition<&str, &[u8]>, key: &str, value: &T) -> Result<()> {
        let bytes = serde_json::to_vec(value)?;
        let tx = self.db.begin_write()?;
        tx.open_table(def)?.insert(key, bytes.as_slice())?;
        tx.commit()?;
        Ok(())
    }
}

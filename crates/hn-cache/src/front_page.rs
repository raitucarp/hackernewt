//! Front-page history: each time the Top list is fetched, its first
//! [`FRONT`] stories are on the front page. Per story, when it first and
//! last was there, its best rank and roughly how long it stayed. Hacker
//! News keeps none of this, so it starts the first time the app looks.

use hn_api::ItemId;
use redb::{ReadableDatabase, ReadableTable, TableDefinition};
use serde::{Deserialize, Serialize};

use crate::entry::now;
use crate::error::Result;
use crate::store::CacheStore;

/// Story id → JSON [`FrontPage`].
const TABLE: TableDefinition<u64, &[u8]> = TableDefinition::new("front_page");
/// Stories on the front page.
pub const FRONT: usize = 30;
/// Sightings further apart than this don't count as one stay.
const GAP: i64 = 90 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrontPage {
    /// When it was first seen on the front page.
    pub first: i64,
    /// When it was last seen there.
    pub last: i64,
    /// Its best rank, 1 being the top.
    pub best: u32,
    /// Its rank when last seen.
    pub rank: u32,
    /// Seconds it stayed, counting sightings up to [`GAP`] apart.
    pub stayed: i64,
}

impl FrontPage {
    fn seen(self, rank: u32, at: i64) -> Self {
        let stayed = self.stayed + if at - self.last <= GAP { (at - self.last).max(0) } else { 0 };
        Self { last: at, best: self.best.min(rank), rank, stayed, ..self }
    }

    /// Whether it is on the front page now (seen within the last gap).
    pub fn now(&self, at: i64) -> bool {
        at - self.last <= GAP
    }
}

impl CacheStore {
    /// Note the front page: the first [`FRONT`] of the Top list `ids`.
    pub fn record_front_page(&self, ids: &[ItemId]) -> Result<()> {
        self.record_front_page_at(ids, now())
    }

    fn record_front_page_at(&self, ids: &[ItemId], at: i64) -> Result<()> {
        let tx = self.db().begin_write()?;
        {
            let mut table = tx.open_table(TABLE)?;
            for (ix, id) in ids.iter().take(FRONT).enumerate() {
                let rank = ix as u32 + 1;
                let old: Option<FrontPage> = table.get(*id)?.and_then(|g| serde_json::from_slice(g.value()).ok());
                let new = old.map_or(FrontPage { first: at, last: at, best: rank, rank, stayed: 0 }, |o| o.seen(rank, at));
                table.insert(*id, serde_json::to_vec(&new)?.as_slice())?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// A story's front-page record, if it was ever seen there.
    pub fn front_page(&self, id: ItemId) -> Option<FrontPage> {
        let read = || -> Result<Option<FrontPage>> {
            let tx = self.db().begin_read()?;
            let table = match tx.open_table(TABLE) {
                Ok(table) => table,
                Err(redb::TableError::TableDoesNotExist(_)) => return Ok(None),
                Err(err) => return Err(err.into()),
            };
            Ok(table.get(id)?.and_then(|g| serde_json::from_slice(g.value()).ok()))
        };
        read().unwrap_or_else(|err| {
            log::warn!("front-page history unavailable: {err}");
            None
        })
    }

    /// Replace a story's record outright (demo mode).
    pub fn put_front_page(&self, id: ItemId, record: &FrontPage) -> Result<()> {
        let tx = self.db().begin_write()?;
        tx.open_table(TABLE)?.insert(id, serde_json::to_vec(record)?.as_slice())?;
        tx.commit()?;
        Ok(())
    }

    /// Forget stories last on the front page more than `max_age_secs` ago.
    pub fn prune_front_page(&self, max_age_secs: i64) -> Result<usize> {
        let cutoff = now() - max_age_secs;
        let tx = self.db().begin_write()?;
        let stale = {
            let mut table = tx.open_table(TABLE)?;
            let mut stale = Vec::new();
            for row in table.iter()? {
                let (k, v) = row?;
                if serde_json::from_slice::<FrontPage>(v.value()).map_or(true, |r| r.last < cutoff) {
                    stale.push(k.value());
                }
            }
            for id in &stale {
                table.remove(*id)?;
            }
            stale.len()
        };
        tx.commit()?;
        Ok(stale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_first_best_and_stay() {
        let dir = tempfile::tempdir().unwrap();
        let store = CacheStore::open(&dir.path().join("c.redb")).unwrap();
        store.record_front_page_at(&[1, 2], 1000).unwrap();
        store.record_front_page_at(&[2, 1], 1600).unwrap();
        // Off the front page for hours: no stay counted for the gap.
        store.record_front_page_at(&[2], 20_000).unwrap();
        let one = store.front_page(1).unwrap();
        assert_eq!((one.first, one.last, one.best, one.rank, one.stayed), (1000, 1600, 1, 2, 600));
        let two = store.front_page(2).unwrap();
        assert_eq!((two.best, two.rank, two.stayed), (1, 1, 600));
        assert_eq!(store.front_page(3), None);
        assert_eq!(store.prune_front_page(-10).unwrap(), 2);
    }
}

//! Reading history: when each story was last opened and how many comments
//! it had then, so the feed can dim read stories and count new comments.

use std::collections::HashMap;

use hn_api::ItemId;
use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::entry::now;
use crate::error::Result;
use crate::store::CacheStore;
use crate::tables::READS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadMark {
    /// Unix seconds of the last visit.
    pub at: i64,
    /// Comment count (`descendants`) seen on that visit.
    pub seen: u32,
}

impl ReadMark {
    /// Comments posted since the last visit.
    pub fn new_since(&self, descendants: u32) -> u32 {
        descendants.saturating_sub(self.seen)
    }
}

impl CacheStore {
    /// Every read mark, for loading at startup.
    pub fn read_marks(&self) -> HashMap<ItemId, ReadMark> {
        let read = || -> Result<HashMap<ItemId, ReadMark>> {
            let tx = self.db().begin_read()?;
            let table = tx.open_table(READS)?;
            let mut out = HashMap::new();
            for row in table.iter()? {
                let (k, v) = row?;
                if let Ok(mark) = serde_json::from_slice(v.value()) {
                    out.insert(k.value(), mark);
                }
            }
            Ok(out)
        };
        read().unwrap_or_else(|err| {
            log::warn!("read marks unavailable: {err}");
            HashMap::new()
        })
    }

    /// Record a visit to `id`, which had `seen` comments at the time.
    pub fn mark_read(&self, id: ItemId, seen: u32) -> Result<ReadMark> {
        let mark = ReadMark { at: now(), seen };
        let bytes = serde_json::to_vec(&mark)?;
        let tx = self.db().begin_write()?;
        tx.open_table(READS)?.insert(id, bytes.as_slice())?;
        tx.commit()?;
        Ok(mark)
    }

    /// Put back a visit exactly as it was (undoing [`Self::forget_read`]).
    pub fn put_read(&self, id: ItemId, mark: ReadMark) -> Result<()> {
        let bytes = serde_json::to_vec(&mark)?;
        let tx = self.db().begin_write()?;
        tx.open_table(READS)?.insert(id, bytes.as_slice())?;
        tx.commit()?;
        Ok(())
    }

    /// Forget the visit to `id`: it reads as unread again.
    pub fn forget_read(&self, id: ItemId) -> Result<()> {
        let tx = self.db().begin_write()?;
        tx.open_table(READS)?.remove(id)?;
        tx.commit()?;
        Ok(())
    }

    /// Forget visits older than `max_age_secs`; returns how many went.
    pub fn prune_reads(&self, max_age_secs: i64) -> Result<usize> {
        let cutoff = now() - max_age_secs;
        let stale: Vec<ItemId> = self.read_marks().into_iter().filter(|(_, m)| m.at < cutoff).map(|(id, _)| id).collect();
        let tx = self.db().begin_write()?;
        {
            let mut table = tx.open_table(READS)?;
            for id in &stale {
                table.remove(*id)?;
            }
        }
        tx.commit()?;
        Ok(stale.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_round_trip_and_count_new_comments() {
        let dir = std::env::temp_dir().join(format!("hn-reads-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = CacheStore::open(&dir.join("t.redb")).unwrap();
        store.mark_read(7, 10).unwrap();
        let mark = store.read_marks()[&7];
        assert_eq!(mark.seen, 10);
        assert_eq!(mark.new_since(14), 4);
        assert_eq!(mark.new_since(3), 0);
        assert_eq!(store.prune_reads(-10).unwrap(), 1);
        assert!(store.read_marks().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }
}

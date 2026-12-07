//! Which stories' scores moved lately, from the score history: the
//! candidates for the Rising page.

use hn_api::ItemId;
use redb::{ReadableDatabase, ReadableTable};

use crate::error::Result;
use crate::history::Sample;
use crate::store::CacheStore;
use crate::tables::HISTORY;

impl CacheStore {
    /// Stories with a sample at or after `since` (unix seconds), most
    /// recently changed first, at most `limit`.
    pub fn active_since(&self, since: i64, limit: usize) -> Vec<ItemId> {
        let read = || -> Result<Vec<(i64, ItemId)>> {
            let tx = self.db().begin_read()?;
            let table = tx.open_table(HISTORY)?;
            let mut found = Vec::new();
            for row in table.iter()? {
                let (k, v) = row?;
                let last = serde_json::from_slice::<Vec<Sample>>(v.value()).ok().and_then(|h| h.last().map(|s| s.at));
                if let Some(at) = last.filter(|at| *at >= since) {
                    found.push((at, k.value()));
                }
            }
            Ok(found)
        };
        let mut found = read().unwrap_or_else(|err| {
            log::warn!("score history unavailable: {err}");
            Vec::new()
        });
        found.sort_by_key(|&(at, id)| std::cmp::Reverse((at, id)));
        found.into_iter().take(limit).map(|(_, id)| id).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_changes_first() {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = CacheStore::open(&dir.path().join("c.redb")).expect("open");
        let s = |at| Sample { at, score: 1, comments: 0 };
        store.put_history(1, &[s(100), s(500)]).expect("put");
        store.put_history(2, &[s(100)]).expect("put");
        store.put_history(3, &[s(900)]).expect("put");
        assert_eq!(store.active_since(400, 10), vec![3, 1]);
        assert_eq!(store.active_since(400, 1), vec![3]);
        assert!(store.active_since(1000, 10).is_empty());
    }
}

//! Score history: each story's points and comment count every time a fresh
//! copy came in, so the app can draw how a story grew. Hacker News keeps no
//! such history, so it starts the first time the app sees a story.

use std::collections::HashMap;

use hn_api::{Item, ItemId, ItemKind};
use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::entry::now;
use crate::error::Result;
use crate::store::CacheStore;
use crate::tables::HISTORY;

/// Samples kept per story; past this, the two closest together merge.
pub const KEEP: usize = 96;
/// Fresh copies closer together than this update the last sample in place.
const MIN_GAP_SECS: i64 = 60;

/// A story's points and comments at one moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sample {
    /// Unix seconds.
    pub at: i64,
    pub score: i64,
    pub comments: i64,
}

impl Sample {
    pub fn of(item: &Item, at: i64) -> Self {
        Self { at, score: item.score, comments: item.descendants }
    }
}

/// Stories and polls have points worth charting; comments and jobs don't.
pub fn tracked(item: &Item) -> bool {
    matches!(item.kind, ItemKind::Story | ItemKind::Poll) && !item.deleted && !item.dead
}

/// Add `sample` to `history` if anything changed. Returns whether it did.
pub fn push(history: &mut Vec<Sample>, sample: Sample) -> bool {
    let len = history.len();
    match history.last_mut() {
        Some(last) if last.score == sample.score && last.comments == sample.comments => return false,
        Some(last) if sample.at - last.at < MIN_GAP_SECS && len > 1 => *last = sample,
        _ => history.push(sample),
    }
    while history.len() > KEEP {
        thin(history);
    }
    true
}

/// Drop the inner sample whose neighbours sit closest together in time,
/// so old stretches lose detail before recent ones.
fn thin(history: &mut Vec<Sample>) {
    let closest = (1..history.len() - 1).min_by_key(|&i| history[i + 1].at - history[i - 1].at);
    if let Some(i) = closest {
        history.remove(i);
    }
}

impl CacheStore {
    /// A story's samples, oldest first (empty when never seen).
    pub fn history(&self, id: ItemId) -> Vec<Sample> {
        self.histories(&[id]).remove(&id).unwrap_or_default()
    }

    /// Samples for every story among `ids` that has any.
    pub fn histories(&self, ids: &[ItemId]) -> HashMap<ItemId, Vec<Sample>> {
        let read = || -> Result<HashMap<ItemId, Vec<Sample>>> {
            let tx = self.db().begin_read()?;
            let table = tx.open_table(HISTORY)?;
            let mut out = HashMap::new();
            for id in ids {
                if let Some(guard) = table.get(*id)? {
                    out.insert(*id, serde_json::from_slice(guard.value())?);
                }
            }
            Ok(out)
        };
        read().unwrap_or_else(|err| {
            log::warn!("score history unavailable: {err}");
            HashMap::new()
        })
    }

    /// Note the points and comments of freshly fetched `items`.
    pub fn record_history(&self, items: &[Item]) -> Result<()> {
        let at = now();
        let tx = self.db().begin_write()?;
        {
            let mut table = tx.open_table(HISTORY)?;
            for item in items.iter().filter(|i| tracked(i)) {
                let mut history: Vec<Sample> = match table.get(item.id)? {
                    Some(guard) => serde_json::from_slice(guard.value()).unwrap_or_default(),
                    None => Vec::new(),
                };
                if push(&mut history, Sample::of(item, at)) {
                    table.insert(item.id, serde_json::to_vec(&history)?.as_slice())?;
                }
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Replace a story's samples outright (demo mode).
    pub fn put_history(&self, id: ItemId, samples: &[Sample]) -> Result<()> {
        let bytes = serde_json::to_vec(samples)?;
        let tx = self.db().begin_write()?;
        tx.open_table(HISTORY)?.insert(id, bytes.as_slice())?;
        tx.commit()?;
        Ok(())
    }

    /// Forget stories last seen more than `max_age_secs` ago; returns how many.
    pub fn prune_history(&self, max_age_secs: i64) -> Result<usize> {
        let cutoff = now() - max_age_secs;
        let tx = self.db().begin_write()?;
        let stale = {
            let mut table = tx.open_table(HISTORY)?;
            let mut stale = Vec::new();
            for row in table.iter()? {
                let (k, v) = row?;
                let last = serde_json::from_slice::<Vec<Sample>>(v.value()).ok().and_then(|h| h.last().map(|s| s.at));
                if last.is_none_or(|at| at < cutoff) {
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

    fn s(at: i64, score: i64, comments: i64) -> Sample {
        Sample { at, score, comments }
    }

    #[test]
    fn only_changes_are_kept() {
        let mut h = Vec::new();
        assert!(push(&mut h, s(0, 1, 0)));
        assert!(!push(&mut h, s(500, 1, 0)));
        assert!(push(&mut h, s(600, 5, 1)));
        // Within a minute of the last one: updated in place.
        assert!(push(&mut h, s(630, 7, 1)));
        assert_eq!(h, vec![s(0, 1, 0), s(630, 7, 1)]);
    }

    #[test]
    fn thinning_keeps_both_ends() {
        let mut h = Vec::new();
        for i in 0..(KEEP as i64 + 20) {
            push(&mut h, s(i * 120, i + 1, 0));
        }
        assert_eq!(h.len(), KEEP);
        assert_eq!(h.first().unwrap().at, 0);
        assert_eq!(h.last().unwrap().score, KEEP as i64 + 20);
    }

    #[test]
    fn stories_round_trip_and_prune() {
        let dir = tempfile::tempdir().unwrap();
        let store = CacheStore::open(&dir.path().join("t.redb")).unwrap();
        let story = Item { id: 9, kind: ItemKind::Story, score: 12, descendants: 3, ..Default::default() };
        let comment = Item { id: 10, kind: ItemKind::Comment, ..Default::default() };
        store.record_history(&[story.clone(), comment]).unwrap();
        store.record_history(&[story]).unwrap();
        let h = store.history(9);
        assert_eq!((h.len(), h[0].score, h[0].comments), (1, 12, 3));
        assert!(store.history(10).is_empty());
        assert_eq!(store.prune_history(3600).unwrap(), 0);
        assert_eq!(store.prune_history(-10).unwrap(), 1);
        assert!(store.histories(&[9]).is_empty());
    }
}

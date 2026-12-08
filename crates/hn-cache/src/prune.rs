//! Keeps the cache bounded: old items are dropped, media is trimmed by age.

use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

use hn_api::Item;
use redb::{ReadableDatabase, ReadableTable};

use crate::entry::{Stamped, now};
use crate::error::Result;
use crate::media::MediaCache;
use crate::store::CacheStore;
use crate::tables::ITEMS;

/// Delete cached items fetched more than `max_age` ago, except the threads
/// of saved items (see [`CacheStore::kept_tree`]). Returns the count.
pub fn prune_items(store: &CacheStore, max_age: Duration) -> Result<usize> {
    let cutoff = now() - max_age.as_secs() as i64;
    let kept = store.kept_tree()?;
    let stale: Vec<u64> = {
        let tx = store.db().begin_read()?;
        let table = tx.open_table(ITEMS)?;
        let mut stale = Vec::new();
        for row in table.iter()? {
            let (key, value) = row?;
            let old = serde_json::from_slice::<Stamped<Item>>(value.value()).map(|s| s.fetched_at <= cutoff).unwrap_or(true);
            if old && !kept.contains(&key.value()) {
                stale.push(key.value());
            }
        }
        stale
    };
    let tx = store.db().begin_write()?;
    {
        let mut table = tx.open_table(ITEMS)?;
        for id in &stale {
            table.remove(*id)?;
        }
    }
    tx.commit()?;
    Ok(stale.len())
}

/// Delete media files not modified within `max_age`. Returns the count.
pub fn prune_media(media: &MediaCache, max_age: Duration) -> usize {
    let cutoff = SystemTime::now() - max_age;
    walk(media.root(), &|path| {
        let modified = fs::metadata(path).and_then(|m| m.modified()).ok();
        modified.is_some_and(|m| m < cutoff) && fs::remove_file(path).is_ok()
    })
}

fn walk(dir: &Path, visit: &dyn Fn(&Path) -> bool) -> usize {
    let Ok(entries) = fs::read_dir(dir) else { return 0 };
    let mut removed = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            removed += walk(&path, visit);
        } else if visit(&path) {
            removed += 1;
        }
    }
    removed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_round_trip_and_prune() {
        let dir = tempfile::tempdir().unwrap();
        let store = CacheStore::open(&dir.path().join("t.redb")).unwrap();
        let item = Item { id: 7, title: Some("hi".into()), ..Default::default() };
        store.put_items(std::slice::from_ref(&item)).unwrap();
        assert_eq!(store.items(&[7, 8]), vec![item]);
        assert!(store.toggle_saved_job(7).unwrap());
        assert_eq!(store.saved_jobs(), vec![7]);
        assert_eq!(prune_items(&store, Duration::from_secs(3600)).unwrap(), 0);
        store.set_kept(&[7]).unwrap();
        assert_eq!(prune_items(&store, Duration::ZERO).unwrap(), 0);
        store.set_kept(&[]).unwrap();
        assert_eq!(prune_items(&store, Duration::ZERO).unwrap(), 1);
    }
}

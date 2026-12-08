//! Saved stories and comments stay readable offline: their ids are kept
//! here, and pruning and clearing the cache leave their whole thread
//! alone: the parents above them and every reply below that was loaded.

use std::collections::HashSet;

use hn_api::{Item, ItemId};
use redb::{ReadableDatabase, ReadableTable};

use crate::entry::Stamped;
use crate::error::Result;
use crate::store::CacheStore;
use crate::tables::{ITEMS, KEPT};

impl CacheStore {
    /// Make `ids` the saved items, replacing the ones kept before.
    pub fn set_kept(&self, ids: &[ItemId]) -> Result<()> {
        let tx = self.db().begin_write()?;
        tx.delete_table(KEPT)?;
        {
            let mut table = tx.open_table(KEPT)?;
            for id in ids {
                table.insert(*id, ())?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// The saved items' ids.
    pub fn kept(&self) -> Result<Vec<ItemId>> {
        let tx = self.db().begin_read()?;
        let table = tx.open_table(KEPT)?;
        let mut out = Vec::new();
        for row in table.iter()? {
            out.push(row?.0.value());
        }
        Ok(out)
    }

    /// Every cached item of the saved items' threads: each saved item, its
    /// parents up to the story, and all its replies that are in the cache.
    pub fn kept_tree(&self) -> Result<HashSet<ItemId>> {
        let tx = self.db().begin_read()?;
        let items = tx.open_table(ITEMS)?;
        let get = |id: ItemId| -> Result<Option<Item>> {
            let Some(value) = items.get(id)? else { return Ok(None) };
            Ok(serde_json::from_slice::<Stamped<Item>>(value.value()).ok().map(|s| s.value))
        };
        let roots = self.kept()?;
        let (mut seen, mut todo) = (HashSet::new(), roots.clone());
        while let Some(id) = todo.pop() {
            if seen.insert(id)
                && let Some(item) = get(id)?
            {
                todo.extend(item.kids);
            }
        }
        // Then the parents, after the replies so a saved story is walked
        // down even when a saved comment of it is walked up first.
        for root in roots {
            let mut up = get(root)?.and_then(|i| i.parent);
            while let Some(id) = up.filter(|id| seen.insert(*id)) {
                up = get(id)?.and_then(|i| i.parent);
            }
        }
        Ok(seen)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: ItemId, parent: Option<ItemId>, kids: &[ItemId]) -> Item {
        Item { id, parent, kids: kids.to_vec(), ..Item::default() }
    }

    #[test]
    fn a_saved_items_thread_is_kept_whole() {
        let dir = tempfile::tempdir().unwrap();
        let store = CacheStore::open(&dir.path().join("t.redb")).unwrap();
        // Story 1 with replies 2 (and its reply 3) and 4; story 9 elsewhere.
        let items = [item(1, None, &[2, 4]), item(2, Some(1), &[3]), item(3, Some(2), &[]), item(4, Some(1), &[]), item(9, None, &[])];
        store.put_items(&items).unwrap();
        store.set_kept(&[1]).unwrap();
        assert_eq!(store.kept_tree().unwrap(), HashSet::from([1, 2, 3, 4]));
        // A saved comment keeps the story above it and its own replies.
        store.set_kept(&[2]).unwrap();
        assert_eq!(store.kept_tree().unwrap(), HashSet::from([1, 2, 3]));
        store.set_kept(&[3, 1]).unwrap();
        assert_eq!(store.kept_tree().unwrap(), HashSet::from([1, 2, 3, 4]));
        store.set_kept(&[]).unwrap();
        assert!(store.kept_tree().unwrap().is_empty());
    }
}

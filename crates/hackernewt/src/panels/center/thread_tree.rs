//! A thread's whole reply tree, for find in a thread: every comment in
//! reading order, and the replies that lead down to one.

use hn_api::{Item, ItemId};

use crate::state::ItemStore;

/// Every comment under `root` in reading order, and the ids not loaded yet.
pub fn walk<'a>(store: &'a ItemStore, root: &Item) -> (Vec<&'a Item>, Vec<ItemId>) {
    let (mut found, mut missing) = (Vec::new(), Vec::new());
    let mut stack: Vec<ItemId> = root.kids.iter().rev().copied().collect();
    while let Some(id) = stack.pop() {
        match store.get(id) {
            Some(item) => {
                stack.extend(item.kids.iter().rev());
                found.push(item);
            }
            None => missing.push(id),
        }
    }
    (found, missing)
}

/// The replies between `root` and `id`, top first, `id` left out.
pub fn path(store: &ItemStore, root: ItemId, id: ItemId) -> Vec<Item> {
    let mut out = Vec::new();
    let mut at = store.get(id).and_then(|i| i.parent);
    while let Some(parent) = at.filter(|p| *p != root) {
        let Some(item) = store.get(parent) else { break };
        out.push(item.clone());
        at = item.parent;
    }
    out.reverse();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: ItemId, parent: ItemId, kids: &[ItemId]) -> Item {
        Item { id, parent: Some(parent), kids: kids.to_vec(), ..Item::default() }
    }

    #[test]
    fn walks_in_reading_order_and_reports_gaps() {
        let mut store = ItemStore::default();
        store.insert_for_test([item(2, 1, &[4, 5]), item(3, 1, &[]), item(4, 2, &[]), item(5, 2, &[9])]);
        let root = Item { id: 1, kids: vec![2, 3, 8], ..Item::default() };
        let (found, missing) = walk(&store, &root);
        assert_eq!(found.iter().map(|i| i.id).collect::<Vec<_>>(), vec![2, 4, 5, 3]);
        assert_eq!(missing, vec![9, 8]);
        assert_eq!(path(&store, 1, 5).iter().map(|i| i.id).collect::<Vec<_>>(), vec![2]);
        assert!(path(&store, 1, 2).is_empty());
    }
}

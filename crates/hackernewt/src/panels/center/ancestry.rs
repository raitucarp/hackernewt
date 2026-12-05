//! Walking up from a post to its story, through the loaded parents.

use hn_api::ItemId;

use crate::state::ItemStore;

/// Most parents shown above a focused post.
const MAX_ANCESTORS: usize = 16;

/// Parents of `id`, oldest first, as far as they are loaded; plus the
/// first missing parent, to fetch next.
pub fn ancestors(store: &ItemStore, id: ItemId) -> (Vec<ItemId>, Option<ItemId>) {
    let mut chain = Vec::new();
    let mut next = store.get(id).and_then(|i| i.parent);
    let mut missing = None;
    while let Some(pid) = next {
        match store.get(pid) {
            Some(parent) if chain.len() < MAX_ANCESTORS => {
                next = parent.parent;
                chain.push(pid);
            }
            Some(_) => break,
            None => {
                missing = Some(pid);
                break;
            }
        }
    }
    chain.reverse();
    (chain, missing)
}

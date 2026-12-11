//! "You were here": in a thread with comments posted since your last
//! visit, the newest comment from before that visit is the last one you
//! could have read. Its card shows a **You were here** chip, and a pill
//! over the replies jumps to it. Worked out from the comments loaded, as
//! the thread draws; kept only while HackerNewt runs, one per story.

use std::collections::HashMap;

use gpui_kit::{App, Global};
use hn_api::{Item, ItemId};

use super::ItemStore;

#[derive(Default)]
struct Here(HashMap<ItemId, ItemId>);

impl Global for Here {}

/// The newest visible comment under `root` posted at or before `since`,
/// of those loaded.
pub fn pick(store: &ItemStore, root: &Item, since: i64) -> Option<ItemId> {
    let mut best: Option<(i64, ItemId)> = None;
    let mut queue: Vec<ItemId> = root.kids.clone();
    while let Some(id) = queue.pop() {
        let Some(item) = store.get(id) else { continue };
        queue.extend(item.kids.iter().copied());
        if item.is_visible() && item.time <= since && best.is_none_or(|b| (item.time, id) > b) {
            best = Some((item.time, id));
        }
    }
    best.map(|(_, id)| id)
}

/// Note `comment` as where you were in `story`, or nothing.
pub fn set(story: ItemId, comment: Option<ItemId>, cx: &mut App) {
    let here = &mut cx.default_global::<Here>().0;
    match comment {
        Some(c) => here.insert(story, c),
        None => here.remove(&story),
    };
}

/// Whether `comment` is where you were in its thread.
pub fn is(comment: ItemId, cx: &App) -> bool {
    cx.try_global::<Here>().is_some_and(|h| h.0.values().any(|c| *c == comment))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_newest_before_the_visit() {
        let mut store = ItemStore::default();
        let at = |id, time, kids: Vec<ItemId>| Item { id, time, kids, parent: Some(1), text: Some("x".into()), by: Some("a".into()), ..Item::default() };
        store.insert_for_test([at(2, 100, vec![4]), at(3, 300, vec![]), at(4, 200, vec![5]), at(5, 400, vec![])]);
        let root = Item { id: 1, kids: vec![2, 3], ..Item::default() };
        assert_eq!(pick(&store, &root, 250), Some(4));
        assert_eq!(pick(&store, &root, 50), None);
    }
}

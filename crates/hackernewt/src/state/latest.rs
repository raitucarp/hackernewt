//! Latest, asked for from outside a thread: while a thread is open, the
//! Live activity column says how many of its comments came in the last
//! hour (or six, or day) and opens that list in the thread (see
//! `panels::center::thread_latest`), as At a glance hands a word to find.

use gpui_kit::{App, Global};
use hn_api::{Item, ItemId};

use super::ItemStore;

/// The spans offered: seconds back, the menu's label, and the list's name.
pub const SPANS: [(i64, &str, &str); 3] = [(3_600, "In the last hour", "the last hour"), (6 * 3_600, "In the last 6 hours", "the last 6 hours"), (86_400, "Today", "the last day")];

#[derive(Default)]
struct Wanted(Option<(ItemId, usize)>);

impl Global for Wanted {}

/// List span `span`'s comments in `story`'s thread, which is on screen.
pub fn want(story: ItemId, span: usize, cx: &mut App) {
    cx.set_global(Wanted(Some((story, span))));
    cx.refresh_windows();
}

/// Whether a list is waiting for `story`'s thread.
pub fn waiting(story: ItemId, cx: &App) -> bool {
    cx.try_global::<Wanted>().and_then(|w| w.0).is_some_and(|(id, _)| id == story)
}

/// The span waiting, taken.
pub fn take(cx: &mut App) -> Option<usize> {
    cx.default_global::<Wanted>().0.take().map(|(_, span)| span)
}

/// Loaded, visible comments under `root` posted at or after `since`.
pub fn count(store: &ItemStore, root: &Item, since: i64) -> usize {
    let (mut n, mut queue) = (0, root.kids.clone());
    while let Some(id) = queue.pop() {
        let Some(item) = store.get(id) else { continue };
        queue.extend(item.kids.iter().copied());
        n += usize::from(item.is_visible() && item.time >= since);
    }
    n
}

/// The shortest span with comments in it, and how many: (span, count).
pub fn nearest(store: &ItemStore, root: &Item, now: i64) -> Option<(usize, usize)> {
    SPANS.iter().enumerate().map(|(ix, (secs, ..))| (ix, count(store, root, now - secs))).find(|(_, n)| *n > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_shortest_busy_span() {
        let now = 1_000_000;
        let mut store = ItemStore::default();
        let at = |id, ago: i64, kids: Vec<ItemId>| Item { id, time: now - ago, kids, parent: Some(1), text: Some("x".into()), by: Some("a".into()), ..Item::default() };
        store.insert_for_test([at(2, 30_000, vec![3]), at(3, 7_200, vec![]), at(4, 90_000, vec![])]);
        let root = Item { id: 1, kids: vec![2, 4], ..Item::default() };
        assert_eq!(nearest(&store, &root, now), Some((1, 1)));
        assert_eq!(count(&store, &root, now - 86_400), 2);
    }
}

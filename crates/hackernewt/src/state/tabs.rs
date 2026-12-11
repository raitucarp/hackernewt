//! Thread tabs: every thread you open gets a tab (up to ten, the oldest
//! closing first), so several conversations stay one click away. Tabs last
//! for the session; switching to one finds the thread as you left it.
//! Each remembers how many comments its thread had when you left it, so
//! the strip can say how many came since.

use std::collections::HashMap;

use gpui_kit::{App, BorrowAppContext as _, Global};
use hn_api::ItemId;

use super::{AppState, Route};

/// More than this and the tab used longest ago closes.
pub const MOST: usize = 10;

#[derive(Default)]
pub struct Tabs {
    open: Vec<ItemId>,
    /// Each tab's comment count when it was last on screen.
    seen: HashMap<ItemId, i64>,
    /// The thread on screen now.
    shown: Option<ItemId>,
    /// Tabs closed this session, the latest last, for Ctrl+Shift+T.
    closed: Vec<ItemId>,
}

impl Global for Tabs {}

pub fn list(cx: &App) -> Vec<ItemId> {
    cx.try_global::<Tabs>().map(|t| t.open.clone()).unwrap_or_default()
}

/// The page changed to `route`: the thread left keeps its comment count
/// for its tab, and a thread opened gets a tab if it has none.
pub fn shown(route: &Route, cx: &mut App) {
    let now = match route {
        Route::Item(id) => Some(*id),
        _ => None,
    };
    let before = cx.try_global::<Tabs>().and_then(|t| t.shown);
    if let Some(id) = now {
        opened(id, cx);
    }
    let store = AppState::items(cx).read(cx);
    let counts: Vec<(ItemId, i64)> = before.into_iter().chain(now).filter_map(|id| Some((id, store.get(id)?.descendants))).collect();
    cx.update_default_global::<Tabs, _>(|tabs, _| {
        tabs.seen.extend(counts);
        tabs.shown = now;
    });
}

/// Comments posted in `id` since its tab was last on screen.
pub fn new_in(id: ItemId, cx: &App) -> i64 {
    let Some(seen) = cx.try_global::<Tabs>().and_then(|t| t.seen.get(&id).copied()) else { return 0 };
    AppState::items(cx).read(cx).get(id).map_or(0, |item| (item.descendants - seen).max(0))
}

/// A thread was opened: give it a tab if it has none.
fn opened(id: ItemId, cx: &mut App) {
    if list(cx).contains(&id) {
        return;
    }
    cx.update_default_global::<Tabs, _>(|tabs, _| {
        tabs.open.push(id);
        if tabs.open.len() > MOST {
            tabs.open.remove(0);
        }
    });
}

/// The thread shown now, if the page is one.
fn current(cx: &App) -> Option<ItemId> {
    match AppState::nav(cx).read(cx).current() {
        Route::Item(id) => Some(*id),
        _ => None,
    }
}

/// Switch to `id`'s tab, finding the thread as it was left.
pub fn show(id: ItemId, cx: &mut App) {
    AppState::nav(cx).update(cx, |nav, cx| nav.revisit(Route::Item(id), cx));
}

/// The next tab (`by` 1) or the previous one (-1), wrapping around.
pub fn cycle(by: isize, cx: &mut App) {
    let open = list(cx);
    if open.is_empty() {
        return;
    }
    let at = current(cx).and_then(|id| open.iter().position(|t| *t == id));
    let next = match at {
        Some(at) => (at as isize + by).rem_euclid(open.len() as isize) as usize,
        None if by < 0 => open.len() - 1,
        None => 0,
    };
    show(open[next], cx);
}

/// Close `id`'s tab. Closing the one on screen shows its neighbour, or
/// goes back when it was the last.
pub fn close(id: ItemId, cx: &mut App) {
    let open = list(cx);
    let Some(at) = open.iter().position(|t| *t == id) else { return };
    cx.update_default_global::<Tabs, _>(|tabs, _| {
        tabs.open.retain(|t| *t != id);
        tabs.closed.retain(|t| *t != id);
        tabs.closed.push(id);
        if tabs.closed.len() > MOST {
            tabs.closed.remove(0);
        }
    });
    if current(cx) != Some(id) {
        cx.refresh_windows();
        return;
    }
    let rest = list(cx);
    match rest.get(at.min(rest.len().saturating_sub(1))) {
        Some(next) => show(*next, cx),
        None => AppState::nav(cx).update(cx, |nav, cx| nav.back(cx)),
    }
}

/// How many closed tabs could be reopened.
pub fn closed(cx: &App) -> usize {
    let open = list(cx);
    cx.try_global::<Tabs>().map_or(0, |t| t.closed.iter().filter(|id| !open.contains(id)).count())
}

/// Reopen the tab closed last, at the end of the strip (Ctrl+Shift+T).
pub fn reopen(cx: &mut App) {
    let open = list(cx);
    let Some(id) = cx.try_global::<Tabs>().and_then(|t| t.closed.iter().rev().find(|id| !open.contains(id)).copied()) else { return };
    cx.update_default_global::<Tabs, _>(|tabs, _| tabs.closed.retain(|t| *t != id));
    AppState::go(Route::Item(id), cx);
}

/// Close the tab on screen (Ctrl+W).
pub fn close_current(cx: &mut App) {
    if let Some(id) = current(cx) {
        close(id, cx);
    }
}

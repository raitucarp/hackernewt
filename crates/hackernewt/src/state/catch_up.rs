//! Catch up: the watched stories with comments you haven't read, one
//! thread after another. Starting takes them in the Watching page's order
//! (most unread first) and opens the first; each thread then says where
//! you are and opens the next. The list is fixed when you start, since
//! opening a thread marks its comments read. It lasts until the last
//! thread, or until you stop; reaching the last notes where you are (see
//! `caught_up`).

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Global};
use hn_api::ItemId;

use super::{AppState, Route, watching};

#[derive(Default)]
struct CatchUp(Vec<ItemId>);

impl Global for CatchUp {}

/// The watched stories with unread comments, most unread first.
fn due(cx: &App) -> Vec<ItemId> {
    let mut ids: Vec<(i64, usize, ItemId)> = watching::list(cx).ids().into_iter().enumerate().map(|(at, id)| (watching::unseen(id, cx), at, id)).filter(|(n, ..)| *n > 0).collect();
    ids.sort_by_key(|&(n, at, _)| (std::cmp::Reverse(n), at));
    ids.into_iter().map(|(.., id)| id).collect()
}

/// How many watched stories have comments you haven't read.
pub fn waiting(cx: &App) -> usize {
    due(cx).len()
}

/// "Catch up: 3 threads with new comments", for the tray.
pub fn tray_label(n: usize) -> String {
    match n {
        0 => "Catch up: nothing new".into(),
        n => format!("Catch up: {n} {} with new comments", crate::util::format::noun(n, "thread", "threads")),
    }
}

/// Start with the first story that has unread comments.
pub fn start(cx: &mut App) {
    if let Some(route) = begin(cx) {
        AppState::go(route, cx);
    }
}

/// Set up a run; where it starts, if anything is new.
pub fn begin(cx: &mut App) -> Option<Route> {
    let queue = due(cx);
    let first = queue.first().copied()?;
    cx.set_global(CatchUp(queue));
    Some(Route::Item(first))
}

/// Where `id` is in the run: (1-based place, how many), if it's in one.
pub fn place(id: ItemId, cx: &App) -> Option<(usize, usize)> {
    let queue = &cx.try_global::<CatchUp>()?.0;
    queue.iter().position(|t| *t == id).map(|at| (at + 1, queue.len()))
}

/// The story after `id`, if there is one.
pub fn after(id: ItemId, cx: &App) -> Option<ItemId> {
    let (at, _) = place(id, cx)?;
    cx.try_global::<CatchUp>()?.0.get(at).copied()
}

/// Open the story after `id`, or finish when it was the last.
pub fn next(id: ItemId, cx: &mut App) {
    match after(id, cx) {
        Some(next) => AppState::go(Route::Item(next), cx),
        None => {
            super::caught_up::note(cx);
            stop(cx);
            if let Some(window) = cx.active_window() {
                let _ = window.update(cx, |_, window, cx| window.push_notification("All caught up", cx));
            }
        }
    }
}

pub fn stop(cx: &mut App) {
    cx.set_global(CatchUp::default());
    cx.refresh_windows();
}

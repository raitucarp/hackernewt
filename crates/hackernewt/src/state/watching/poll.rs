//! Keeping watched stories fresh. They load at start and come again
//! whenever the live stream reports them changed, and every two minutes
//! in case a report was missed. Each time, new comments are noted and,
//! if you like, announced.

use std::time::Duration;

use gpui_kit::{App, BorrowAppContext as _};
use hn_api::ItemId;

use super::{Watching, alerts, list, recount, save};
use crate::state::AppState;
use crate::state::batch::Changed;

/// How often every watched story is fetched again regardless.
const EVERY: Duration = Duration::from_secs(2 * 60);
/// Hacker News closes a story to new comments after about two weeks, so
/// older ones aren't fetched again.
const OPEN_FOR: i64 = 15 * 24 * 60 * 60;

pub(super) fn init(cx: &mut App) {
    cx.subscribe(&AppState::items(cx), |_, changed: &Changed<ItemId>, cx| {
        if changed.touches(&list(cx).ids()) {
            take_in(cx);
        }
    })
    .detach();
    cx.spawn(async move |cx| {
        loop {
            cx.update(fetch);
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

/// Load the watched stories not loaded yet, and fetch the open ones again.
pub(super) fn fetch(cx: &mut App) {
    let ids = list(cx).ids();
    if ids.is_empty() {
        return;
    }
    let since = hn_cache::now() - OPEN_FOR;
    let store = AppState::items(cx).read(cx);
    let open: Vec<ItemId> = ids.iter().copied().filter(|id| store.get(*id).is_some_and(|item| item.time >= since)).collect();
    AppState::items(cx).update(cx, |store, cx| {
        store.ensure(ids, cx);
        store.refresh(&open, cx);
    });
}

/// Watched stories changed: note new comments, announce them, count again.
fn take_in(cx: &mut App) {
    let store = AppState::items(cx).read(cx);
    let fresh: Vec<(ItemId, i64)> = list(cx).ids().into_iter().filter_map(|id| store.get(id).map(|item| (id, item.descendants))).collect();
    let news = cx.update_global::<Watching, _>(|state, _| {
        let before = state.list.clone();
        let news = state.list.observe(&fresh);
        if state.list != before {
            save(&state.path, &state.list);
        }
        news
    });
    alerts::announce(news, cx);
    recount(cx);
}

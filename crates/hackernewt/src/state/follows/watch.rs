//! Keeping up with the people you follow. Their profiles load at start and
//! are fetched again whenever Hacker News reports them changed (which is
//! what posting does), and every few minutes in case a report was missed.
//! Each time, new posts are counted and, if you like, announced.

use std::time::Duration;

use gpui_kit::{App, BorrowAppContext as _};
use hn_api::ItemId;

use super::{Follows, alerts, list, save};
use crate::state::AppState;
use crate::state::batch::Changed;

/// How often everyone you follow is fetched again regardless.
const EVERY: Duration = Duration::from_secs(5 * 60);

pub(super) fn init(cx: &mut App) {
    cx.subscribe(&AppState::users(cx), |_, changed: &Changed<String>, cx| {
        let names: Vec<String> = list(cx).names().into_iter().filter(|name| changed.0.contains(name)).collect();
        if !names.is_empty() {
            take_in(&names, cx);
        }
    })
    .detach();
    cx.spawn(async move |cx| {
        loop {
            cx.update(fetch_everyone);
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

/// Ask for everyone's profile: loads the ones not loaded yet, and fetches
/// the rest again.
fn fetch_everyone(cx: &mut App) {
    let names = list(cx).names();
    if names.is_empty() {
        return;
    }
    AppState::users(cx).update(cx, |users, cx| {
        for name in &names {
            users.ensure_user(name, cx);
        }
        users.refresh(&names, cx);
    });
}

/// `names` (people you follow) have fresh profiles: note their new posts,
/// announce the ones nobody told you about, and count again.
fn take_in(names: &[String], cx: &mut App) {
    let users = AppState::users(cx).read(cx);
    let profiles: Vec<(String, Vec<ItemId>)> = names.iter().filter_map(|name| Some((name.clone(), users.user(name)?.submitted.clone()))).collect();
    let news = cx.update_global::<Follows, _>(|state, _| {
        let before = state.list.clone();
        let news: Vec<ItemId> = profiles.iter().flat_map(|(name, submitted)| state.list.observe(name, submitted, state.skip)).collect();
        if state.list != before {
            save(&state.path, &state.list);
        }
        news
    });
    alerts::announce(news, cx);
    recount(cx);
}

/// Count unseen posts again; repaint if the number changed.
pub(super) fn recount(cx: &mut App) {
    let count = super::unseen(cx).len();
    let changed = cx.update_global::<Follows, _>(|state, _| std::mem::replace(&mut state.unseen, count) != count);
    if changed {
        cx.refresh_windows();
    }
}

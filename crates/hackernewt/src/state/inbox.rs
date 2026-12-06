//! The replies inbox. Every few minutes, and soon after the live stream
//! reports a change to one of the watched posts, it looks for new direct
//! replies to the user's newest posts. Unread means newer than the newest
//! reply already seen; opening the Inbox page marks everything seen.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use gpui_kit::{App, AppContext as _, Global};
use hn_api::ItemId;
use hn_sync::{Replies, SyncMode};
use serde::{Deserialize, Serialize};

use super::{AppState, LiveEvent, account, prefs};

const KEY: &str = "inbox";
const EVERY: Duration = Duration::from_secs(5 * 60);
/// Live changes to a watched post trigger a check at most this often.
const QUICKEST: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    /// Chosen on the Inbox page; `None` follows the signed-in account.
    name: Option<String>,
    /// Whose replies `seen` refers to.
    seen_for: String,
    /// Time of the newest reply already seen, Unix seconds.
    seen: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Idle,
    Checking,
    Failed,
}

pub struct Inbox {
    saved: Saved,
    pub status: Status,
    last: Option<Instant>,
    /// Whose posts `watched` and `replies` belong to.
    found_for: Option<String>,
    watched: HashSet<ItemId>,
    /// Reply ids and times, newest first.
    replies: Vec<(ItemId, i64)>,
    /// Replies newer than this were unread when the page opened.
    pub new_after: i64,
}

impl Global for Inbox {}

pub fn init(cx: &mut App) {
    let saved: Saved = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    let new_after = saved.seen;
    cx.set_global(Inbox { saved, status: Status::Idle, last: None, found_for: None, watched: HashSet::new(), replies: Vec::new(), new_after });
    cx.subscribe(&AppState::live(cx), |_, event: &LiveEvent, cx| {
        let LiveEvent::Items(ids) = event else { return };
        let inbox = get(cx);
        let recent = inbox.last.is_some_and(|at| at.elapsed() < QUICKEST);
        if !recent && ids.iter().any(|id| inbox.watched.contains(id)) {
            check_quietly(cx);
        }
    })
    .detach();
    cx.spawn(async move |cx| {
        loop {
            cx.update(check_quietly);
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

fn get(cx: &App) -> &Inbox {
    cx.global::<Inbox>()
}

/// The watched username: the one chosen on the Inbox page, else the account's.
pub fn name(cx: &App) -> Option<String> {
    get(cx).saved.name.clone().or_else(|| account::user(cx))
}

/// Whether a name was chosen on the Inbox page (instead of the account's).
pub fn chosen(cx: &App) -> bool {
    get(cx).saved.name.is_some()
}

/// Replies found for the current name, newest first.
pub fn replies(cx: &App) -> Vec<ItemId> {
    let inbox = get(cx);
    if inbox.found_for != name(cx) {
        return Vec::new();
    }
    inbox.replies.iter().map(|(id, _)| *id).collect()
}

/// Whether a check for the current name has finished.
pub fn checked(cx: &App) -> bool {
    let inbox = get(cx);
    inbox.found_for.is_some() && inbox.found_for == name(cx)
}

pub fn unread(cx: &App) -> usize {
    let inbox = get(cx);
    if !checked(cx) {
        return 0;
    }
    inbox.replies.iter().filter(|(_, time)| *time > inbox.saved.seen).count()
}

/// Watch another username; empty goes back to following the account.
pub fn set_name(name: &str, cx: &mut App) {
    let name = name.trim().trim_start_matches('@').trim();
    cx.global_mut::<Inbox>().saved.name = (!name.is_empty()).then(|| name.to_string());
    save(cx);
    check(cx);
}

/// The Inbox page opened: remember what was unread, then mark it all seen.
pub fn open(cx: &mut App) {
    let seen = get(cx).saved.seen;
    cx.global_mut::<Inbox>().new_after = seen;
    mark_seen(cx);
}

/// Everything found so far counts as seen.
pub fn mark_seen(cx: &mut App) {
    let inbox = get(cx);
    let newest = inbox.replies.first().map(|(_, time)| *time).unwrap_or(0);
    if checked(cx) && newest > inbox.saved.seen {
        cx.global_mut::<Inbox>().saved.seen = newest;
        save(cx);
    }
}

/// The timer's and the live stream's check: skipped while sync is paused.
fn check_quietly(cx: &mut App) {
    if prefs::get(cx).sync != SyncMode::Paused {
        check(cx);
    }
}

/// Look for new replies now.
pub fn check(cx: &mut App) {
    let Some(name) = name(cx) else { return };
    if get(cx).status == Status::Checking {
        return;
    }
    cx.global_mut::<Inbox>().status = Status::Checking;
    cx.refresh_windows();
    let task = AppState::hub(cx).replies_to(name.clone());
    cx.spawn(async move |cx| {
        let found = task.await;
        cx.update(|cx| finish(name, found, cx));
    })
    .detach();
}

fn finish(name: String, found: Option<Replies>, cx: &mut App) {
    if self::name(cx).as_ref() != Some(&name) {
        // The name changed during the check: look again for the new one.
        cx.global_mut::<Inbox>().status = Status::Idle;
        return check(cx);
    }
    let inbox = cx.global_mut::<Inbox>();
    inbox.last = Some(Instant::now());
    let Some(found) = found else {
        inbox.status = Status::Failed;
        cx.refresh_windows();
        return;
    };
    inbox.status = Status::Idle;
    inbox.found_for = Some(name.clone());
    inbox.watched = found.posts.iter().map(|post| post.id).collect();
    inbox.replies = found.replies.iter().map(|reply| (reply.id, reply.time)).collect();
    // The first check for a name: what is already there is not news.
    if inbox.saved.seen_for != name {
        inbox.saved.seen_for = name.clone();
        inbox.saved.seen = hn_cache::now();
        inbox.new_after = inbox.saved.seen;
        save(cx);
    }
    log::info!("inbox: {} replies to {name}'s last {} posts, {} unread", found.replies.len(), found.posts.len(), unread(cx));
    let items = found.posts.into_iter().chain(found.replies).collect();
    AppState::items(cx).update(cx, |store, cx| store.insert(items, cx));
    cx.refresh_windows();
}

fn save(cx: &mut App) {
    let (store, saved) = (AppState::hub(cx).store().clone(), get(cx).saved.clone());
    cx.background_spawn(async move {
        if let Err(err) = store.set_setting(KEY, &saved) {
            log::warn!("could not save the inbox state: {err}");
        }
    })
    .detach();
}

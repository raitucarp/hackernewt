//! Your posts' progress: the watched user's stories from the last two
//! days are fetched again every five minutes, which adds to their points
//! history (the line drawn beside them), and reaching the front page (the
//! first thirty of Top) is announced once per story: a toast while
//! HackerNewt is in front, a system notification otherwise.

use std::time::Duration;

use gpui_kit::{App, AppContext as _, Global, SystemNotification};
use hn_api::{Item, ItemId, StoryList};
use serde::{Deserialize, Serialize};

use super::{AppState, Route, inbox, karma};

const KEY: &str = "front_page_seen";
const EVERY: Duration = Duration::from_secs(5 * 60);
/// Stories younger than this are followed.
const RECENT: i64 = 48 * 3600;
/// The front page is the first this many of Top.
pub const FRONT: usize = 30;
const TAG: &str = "front-";

/// Whose stories were announced, and which.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
struct Seen {
    name: String,
    announced: Vec<ItemId>,
}

impl Global for Seen {}

pub fn init(cx: &mut App) {
    let seen: Seen = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(seen);
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(Duration::from_secs(20)).await;
            cx.update(check);
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

/// The watched user's stories from the last two days, newest first.
pub fn recent(cx: &App) -> Vec<Item> {
    let now = hn_cache::now();
    let mut items: Vec<Item> = AppState::items(cx).read(cx).many(&inbox::posts(cx)).into_iter().filter(|i| hn_cache::history::tracked(i) && now - i.time < RECENT).collect();
    items.sort_by_key(|i| std::cmp::Reverse(i.time));
    items
}

/// Where `id` stands on the front page (1 is the top), if it's there.
pub fn rank(id: ItemId, cx: &App) -> Option<usize> {
    let top = AppState::hub(cx).store().list(StoryList::Top)?.value;
    top.iter().take(FRONT).position(|t| *t == id).map(|at| at + 1)
}

fn check(cx: &mut App) {
    let Some(name) = inbox::name(cx) else { return };
    karma::look(&name, cx);
    let recent = recent(cx);
    let ids: Vec<ItemId> = recent.iter().map(|i| i.id).collect();
    if !ids.is_empty() {
        AppState::items(cx).update(cx, |store, cx| store.refresh(&ids, cx));
    }
    let front: Vec<(Item, usize)> = recent.into_iter().filter_map(|i| Some((rank(i.id, cx)?, i)).map(|(r, i)| (i, r))).collect();
    let seen = cx.global::<Seen>().clone();
    // A new name: what is already on the front page is not news.
    let first = seen.name != name;
    let news: Vec<(Item, usize)> = if first {
        Vec::new()
    } else {
        front.iter().filter(|(i, _)| !seen.announced.contains(&i.id)).cloned().collect()
    };
    if !first && news.is_empty() {
        return;
    }
    let mut next = if first { Seen { name, announced: Vec::new() } } else { seen };
    let fresh: Vec<ItemId> = front.iter().map(|(i, _)| i.id).filter(|id| !next.announced.contains(id)).collect();
    next.announced.extend(fresh);
    let keep = next.announced.len().saturating_sub(200);
    next.announced.drain(..keep);
    cx.set_global(next.clone());
    let store = AppState::hub(cx).store().clone();
    cx.background_spawn(async move {
        if let Err(err) = store.set_setting(KEY, &next) {
            log::warn!("could not save front page news: {err}");
        }
    })
    .detach();
    for (item, rank) in news {
        announce(&item, rank, cx);
    }
}

fn announce(item: &Item, rank: usize, cx: &mut App) {
    log::info!("progress: {} reached #{rank}", item.id);
    if cx.active_window().is_some() {
        crate::ui::toast::show(format!("Your story is on the front page at #{rank}: {}", item.title()), None, cx);
        return;
    }
    let note = SystemNotification {
        tag: format!("{TAG}{}", item.id).into(),
        title: format!("Your story reached the front page at #{rank}").into(),
        body: item.title().to_string().into(),
        actions: Vec::new(),
    };
    super::quiet::show(note, ("story", "stories"), cx);
}

/// Where a front page notification goes when clicked.
pub fn route(tag: &str) -> Option<Route> {
    tag.strip_prefix(TAG).and_then(|id| id.parse().ok()).map(Route::Item)
}

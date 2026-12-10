//! Author follow-ups: when the person who posted a story you read answers
//! in its thread after you read it. Every so often the stories you read in
//! the last few days are checked with Hacker News search (the poster's
//! comments in that story since your visit). Such stories get a line in
//! History, and a system notification while HackerNewt is in the
//! background (Settings, Account, Watching). Opening the story again
//! clears it, as the visit is newer than the answers.

use std::collections::HashMap;
use std::time::Duration;

use gpui_kit::{App, BorrowAppContext as _, Global, SystemNotification};
use hn_api::ItemId;
use hn_api::algolia::{SearchQuery, SearchSort, SearchTag};

use super::{AppState, Route, prefs, reading};

/// How far back read stories are checked.
const DAYS: i64 = 3 * 86_400;
/// Stories checked at most each time, latest read first.
const MOST: usize = 25;
const EVERY: Duration = Duration::from_secs(20 * 60);
const TAG: &str = "followup-";

/// What was found for one story: the poster's name, how many answers
/// since your visit, and when the latest was posted.
#[derive(Clone, Debug, PartialEq)]
pub struct FollowUp {
    pub poster: String,
    pub count: usize,
    pub latest: i64,
}

#[derive(Default)]
struct Found(HashMap<ItemId, FollowUp>);

impl Global for Found {}

/// The poster's answers in story `id` since you last read it, if any.
pub fn get(id: ItemId, cx: &App) -> Option<FollowUp> {
    let found = cx.try_global::<Found>()?.0.get(&id)?;
    let read = reading::mark(id, cx).map_or(0, |m| m.at);
    (found.latest > read).then(|| found.clone())
}

/// Where clicking a notification with `tag` goes, if it is one of these.
pub fn route(tag: &str) -> Option<Route> {
    tag.strip_prefix(TAG).and_then(|id| id.parse().ok()).map(Route::Item)
}

pub fn init(cx: &mut App) {
    cx.set_global(Found::default());
    if crate::demo::get(cx).is_some() {
        return;
    }
    cx.spawn(async move |cx| {
        cx.background_executor().timer(Duration::from_secs(90)).await;
        loop {
            let checks = cx.update(checks);
            for (id, poster, since) in checks {
                let query = SearchQuery::new("").tag(SearchTag::Comment).author(poster.clone()).in_story(id).since(since + 1).sort(SearchSort::Date).per_page(50);
                let search = cx.update(|cx| AppState::hub(cx).search(query));
                if let Some(found) = search.await {
                    let latest = found.hits.iter().map(|h| h.created_at_i).max().unwrap_or(0);
                    let follow = FollowUp { poster, count: found.hits.len(), latest };
                    cx.update(|cx| record(id, follow, cx));
                }
                cx.background_executor().timer(Duration::from_secs(2)).await;
            }
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

/// The stories to check: read in the last few days and posted by someone
/// else, with the poster and when you read it.
fn checks(cx: &mut App) -> Vec<(ItemId, String, i64)> {
    let now = hn_cache::now();
    let me = crate::state::account::user(cx);
    let store = AppState::items(cx).read(cx);
    let mut read: Vec<(ItemId, i64)> = reading::history(cx).into_iter().filter(|(_, m)| now - m.at <= DAYS).map(|(id, m)| (id, m.at)).collect();
    read.sort_by_key(|&(_, at)| std::cmp::Reverse(at));
    read.into_iter()
        .filter_map(|(id, at)| {
            let story = store.get(id).filter(|s| s.title.is_some())?;
            let poster = story.by.clone().filter(|by| Some(by.as_str()) != me.as_deref())?;
            Some((id, poster, at))
        })
        .take(MOST)
        .collect()
}

/// Keep what was found for `id`, and announce answers not seen before.
fn record(id: ItemId, follow: FollowUp, cx: &mut App) {
    let before = cx.global::<Found>().0.get(&id).map_or(0, |f| f.latest);
    if follow.count == 0 {
        cx.update_global::<Found, _>(|found, _| found.0.remove(&id));
        return;
    }
    let fresh = follow.latest > before;
    cx.update_global::<Found, _>(|found, _| found.0.insert(id, follow.clone()));
    cx.refresh_windows();
    if fresh && prefs::get(cx).notify_followups && cx.active_window().is_none() {
        let title = AppState::items(cx).read(cx).get(id).map(|s| s.title().to_string()).unwrap_or_default();
        let answers = if follow.count == 1 {
            "a new comment".to_string()
        } else {
            format!("{} new comments", follow.count)
        };
        let note = SystemNotification {
            tag: format!("{TAG}{id}").into(),
            title: format!("{} answered in their thread", follow.poster).into(),
            body: format!("{title}: {answers} since you read it").into(),
            actions: Vec::new(),
        };
        crate::state::quiet::show(note, ("follow-up", "follow-ups"), cx);
    }
}

/// Demo mode: `"followups": { "<id>": { "poster", "count", "ago" } }`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(map) = app.get("followups").and_then(|v| v.as_object()) else { return };
    let now = hn_cache::now();
    let found = map.iter().filter_map(|(id, v)| {
        let follow = FollowUp { poster: v.get("poster")?.as_str()?.to_string(), count: v.get("count")?.as_u64()? as usize, latest: now - v.get("ago")?.as_i64()? };
        Some((id.parse().ok()?, follow))
    });
    cx.set_global(Found(found.collect()));
}

//! Saved searches: a search you pin stays in the left panel, with how many
//! posts matching it have appeared since you last opened it. HackerNewt
//! asks Hacker News's search every few minutes; opening the search from the
//! panel (or pinning it) counts as having seen everything so far.

use std::collections::HashMap;
use std::time::Duration;

use gpui_kit::{App, AppContext as _, BorrowAppContext as _, Global};
use hn_api::algolia::{SearchQuery, SearchSort};
use serde::{Deserialize, Serialize};

use super::AppState;

const KEY: &str = "saved_searches";
/// How often each saved search is asked about again.
const EVERY: Duration = Duration::from_secs(10 * 60);

/// One pinned search: its text as typed (`by:name` included) and when you
/// last saw its results.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pinned {
    pub text: String,
    pub seen: i64,
}

#[derive(Default)]
pub struct SavedSearches {
    list: Vec<Pinned>,
    /// New matches per search, as last counted.
    fresh: HashMap<String, u64>,
}

impl Global for SavedSearches {}

pub fn init(cx: &mut App) {
    let list: Vec<Pinned> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(SavedSearches { list, fresh: HashMap::new() });
    cx.spawn(async move |cx| {
        loop {
            cx.update(check);
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

pub fn list(cx: &App) -> Vec<Pinned> {
    cx.try_global::<SavedSearches>().map(|s| s.list.clone()).unwrap_or_default()
}

pub fn is_pinned(text: &str, cx: &App) -> bool {
    cx.try_global::<SavedSearches>().is_some_and(|s| s.list.iter().any(|p| p.text.eq_ignore_ascii_case(text.trim())))
}

/// Posts matching `text` since you last opened it.
pub fn fresh(text: &str, cx: &App) -> u64 {
    cx.try_global::<SavedSearches>().and_then(|s| s.fresh.get(text).copied()).unwrap_or(0)
}

fn save(cx: &mut App) {
    let (store, list) = (AppState::hub(cx).store().clone(), list(cx));
    cx.background_spawn(async move {
        if let Err(err) = store.set_setting(KEY, &list) {
            log::warn!("could not save saved searches: {err}");
        }
    })
    .detach();
    cx.refresh_windows();
}

/// Pin `text`, or unpin it if it already is; returns whether it's pinned now.
pub fn toggle(text: &str, cx: &mut App) -> bool {
    let text = text.trim().to_string();
    if text.is_empty() {
        return false;
    }
    let pinned = cx.update_global::<SavedSearches, _>(|s, _| {
        if let Some(at) = s.list.iter().position(|p| p.text.eq_ignore_ascii_case(&text)) {
            s.list.remove(at);
            false
        } else {
            s.list.push(Pinned { text: text.clone(), seen: hn_cache::now() });
            true
        }
    });
    save(cx);
    pinned
}

/// You've seen `text`'s results: nothing is new any more.
pub fn opened(text: &str, cx: &mut App) {
    cx.update_global::<SavedSearches, _>(|s, _| {
        if let Some(p) = s.list.iter_mut().find(|p| p.text.eq_ignore_ascii_case(text)) {
            p.seen = hn_cache::now();
        }
        s.fresh.remove(text);
    });
    save(cx);
}

/// `text` as a query for posts after `since`: its words and `by:name`.
pub fn query(text: &str, since: i64) -> SearchQuery {
    let words = crate::panels::titlebar::parse_words(text);
    let query = SearchQuery::new(words.text).sort(SearchSort::Date).since(since + 1).per_page(1);
    match words.author {
        Some(name) => query.author(name),
        None => query,
    }
}

/// The demo's searches, `"saved_searches": { "list": { text: fresh },
/// "quiet": [text] }`, with their counts made up.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(demo) = app.get("saved_searches") else { return };
    let counts = demo.get("list").and_then(|l| l.as_object()).into_iter().flatten();
    let counts: Vec<(String, u64)> = counts.filter_map(|(text, n)| Some((text.clone(), n.as_u64()?))).collect();
    let list = counts.iter().map(|(text, _)| Pinned { text: text.clone(), seen: hn_cache::now() }).collect();
    cx.set_global(SavedSearches { list, fresh: counts.into_iter().collect() });
    let quiet = demo.get("quiet").and_then(|q| q.as_array()).into_iter().flatten().filter_map(|t| Some(t.as_str()?.to_lowercase())).collect();
    super::search_alerts::set_demo(quiet, cx);
}

/// Count each saved search's new posts.
fn check(cx: &mut App) {
    if crate::ui::offline_note::offline(cx) || crate::demo::get(cx).is_some() {
        return;
    }
    let hub = AppState::hub(cx).clone();
    for pinned in list(cx) {
        let ask = hub.search(query(&pinned.text, pinned.seen));
        cx.spawn(async move |cx| {
            let Some(found) = ask.await else { return };
            cx.update(|cx| {
                super::search_alerts::counted(&pinned.text, found.total, cx);
                cx.update_global::<SavedSearches, _>(|s, _| s.fresh.insert(pinned.text, found.total));
                cx.refresh_windows();
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn queries_keep_the_author_and_ask_for_newer_posts() {
        let query = super::query("sqlite by:pg", 100);
        assert_eq!((query.text.as_str(), query.author.as_deref(), query.since), ("sqlite", Some("pg"), Some(101)));
    }
}

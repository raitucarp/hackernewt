//! Feeds of your own: a feed (Top, New, …) narrowed to stories that
//! match some words and have enough points, saved as a row in the left
//! panel. Made from a feed's header ("Save as a feed of your own"), kept
//! in the cache's settings.

use gpui_kit::{App, BorrowAppContext as _, Global};
use hn_api::{Item, StoryList};
use serde::{Deserialize, Serialize};

use super::AppState;

const KEY: &str = "custom_feeds";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Feed {
    pub id: String,
    pub name: String,
    /// The feed it narrows.
    pub base: StoryList,
    /// A story matches if its title or site holds any of these (no words:
    /// every story).
    #[serde(default)]
    pub words: Vec<String>,
    #[serde(default)]
    pub min_points: i64,
    /// An RSS file kept up to date with it (see `feed_rss`).
    #[serde(default)]
    pub rss: Option<String>,
}

impl Feed {
    pub fn matches(&self, item: &Item) -> bool {
        if item.score < self.min_points {
            return false;
        }
        if self.words.is_empty() {
            return true;
        }
        let haystack = format!("{} {}", item.title.as_deref().unwrap_or_default(), item.domain().unwrap_or_default()).to_lowercase();
        self.words.iter().any(|w| haystack.contains(&w.to_lowercase()))
    }

    /// "Top · rust, wasm · 100+ points".
    pub fn summary(&self) -> String {
        let mut parts = vec![self.base.label().to_string()];
        if !self.words.is_empty() {
            parts.push(self.words.join(", "));
        }
        if self.min_points > 0 {
            parts.push(format!("{}+ points", self.min_points));
        }
        parts.join(" · ")
    }
}

/// "rust, wasm" as words: split on commas, trimmed, blanks dropped.
pub fn words(text: &str) -> Vec<String> {
    text.split(',').map(|w| w.trim().to_string()).filter(|w| !w.is_empty()).collect()
}

/// A first name for a new feed: its words, or the feed and minimum.
pub fn suggested_name(base: StoryList, words: &[String], min_points: i64) -> String {
    match (words.is_empty(), min_points) {
        (false, _) => words.join(", "),
        (true, 0) => format!("My {}", base.label()),
        (true, n) => format!("{} {n}+", base.label()),
    }
}

#[derive(Default)]
struct Feeds(Vec<Feed>);

impl Global for Feeds {}

pub fn init(cx: &mut App) {
    let list: Vec<Feed> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(Feeds(list));
}

pub fn list(cx: &App) -> &[Feed] {
    cx.try_global::<Feeds>().map_or(&[], |f| &f.0)
}

pub fn get(id: &str, cx: &App) -> Option<Feed> {
    list(cx).iter().find(|f| f.id == id).cloned()
}

fn change<R>(cx: &mut App, f: impl FnOnce(&mut Vec<Feed>) -> R) -> R {
    let out = cx.update_global::<Feeds, _>(|feeds, _| f(&mut feeds.0));
    let (store, list) = (AppState::hub(cx).store().clone(), list(cx).to_vec());
    cx.background_executor()
        .spawn(async move {
            if let Err(err) = store.set_setting(KEY, &list) {
                log::warn!("could not save your feeds: {err}");
            }
        })
        .detach();
    cx.refresh_windows();
    out
}

/// Save a new feed; returns its id.
pub fn create(name: &str, base: StoryList, words: Vec<String>, min_points: i64, cx: &mut App) -> String {
    change(cx, |feeds| {
        let mut n = feeds.len() + 1;
        while feeds.iter().any(|f| f.id == format!("feed-{n}")) {
            n += 1;
        }
        let id = format!("feed-{n}");
        feeds.push(Feed { id: id.clone(), name: name.trim().to_string(), base, words, min_points, rss: None });
        id
    })
}

/// Change a feed (its name or words); nothing if it's gone.
pub fn edit(id: &str, cx: &mut App, f: impl FnOnce(&mut Feed)) {
    change(cx, |feeds| feeds.iter_mut().find(|feed| feed.id == id).map(f));
}

/// Take a feed away; what comes back (and where it was) puts it back.
pub fn remove(id: &str, cx: &mut App) -> Option<(usize, Feed)> {
    change(cx, |feeds| feeds.iter().position(|f| f.id == id).map(|at| (at, feeds.remove(at))))
}

pub fn restore((at, feed): (usize, Feed), cx: &mut App) {
    change(cx, |feeds| feeds.insert(at.min(feeds.len()), feed));
}

/// Demo mode: `"custom_feeds": [{ "id", "name", "base", "words", "min_points" }]`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    if let Some(list) = app.get("custom_feeds").and_then(|v| serde_json::from_value::<Vec<Feed>>(v.clone()).ok()) {
        cx.set_global(Feeds(list));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn story(title: &str, url: &str, score: i64) -> Item {
        Item { id: 1, title: Some(title.into()), url: Some(url.into()), score, ..Item::default() }
    }

    #[test]
    fn any_word_in_title_or_site_and_enough_points() {
        let feed = Feed { id: "f".into(), name: "R".into(), base: StoryList::Top, words: words("Rust, sqlite ,"), min_points: 50, rss: None };
        assert_eq!(feed.words, ["Rust", "sqlite"]);
        assert!(feed.matches(&story("Writing a kernel in rust", "https://a.dev/x", 80)));
        assert!(feed.matches(&story("A new database", "https://sqlite.org/news", 60)));
        assert!(!feed.matches(&story("Writing a kernel in rust", "https://a.dev/x", 20)));
        assert!(!feed.matches(&story("Go generics", "https://b.dev", 900)));
        assert_eq!(feed.summary(), "Top Stories · Rust, sqlite · 50+ points");
    }

    #[test]
    fn names_from_words_or_minimum() {
        assert_eq!(suggested_name(StoryList::Show, &[], 0), "My Show HN");
        assert_eq!(suggested_name(StoryList::Top, &[], 100), "Top Stories 100+");
        assert_eq!(suggested_name(StoryList::Top, &words("rust, go"), 100), "rust, go");
    }
}

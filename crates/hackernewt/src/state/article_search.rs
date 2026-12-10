//! Search inside kept articles, for the search box: asked once per set of
//! words, in the background, and kept until the words change; when nothing
//! matched it asks again after a few seconds, as articles of stories just
//! saved may have arrived since. Kept articles are those of saved stories
//! and of the morning download.

use std::time::{Duration, Instant};

use gpui_kit::{App, Global};
use hn_cache::ArticleHit;

use super::AppState;

const LIMIT: usize = 5;
const RETRY: Duration = Duration::from_secs(5);

#[derive(Default)]
struct Found {
    words: Vec<String>,
    hits: Vec<ArticleHit>,
    asked: Option<Instant>,
}

impl Global for Found {}

/// The words of `query` worth looking for in articles: plain words, not
/// `by:name` or `#123`, lowercased; none unless one has three letters.
pub fn words(query: &str) -> Vec<String> {
    let words: Vec<String> = query.split_whitespace().filter(|w| !w.contains(':') && !w.starts_with('#')).map(str::to_lowercase).filter(|w| w.chars().count() >= 2).collect();
    if words.iter().any(|w| w.chars().count() >= 3) { words } else { Vec::new() }
}

/// The kept articles matching `query`, as far as known; asks the cache
/// the first time these words are seen, and repaints when it answers.
pub fn hits(query: &str, cx: &mut App) -> Vec<ArticleHit> {
    let words = words(query);
    {
        let found = cx.default_global::<Found>();
        let stale = found.hits.is_empty() && found.asked.is_some_and(|at| at.elapsed() > RETRY);
        if found.words == words && !stale {
            return found.hits.clone();
        }
        found.words = words.clone();
        found.hits.clear();
        found.asked = Some(Instant::now());
    }
    if words.is_empty() {
        return Vec::new();
    }
    let task = AppState::hub(cx).search_articles(words.clone(), LIMIT);
    cx.spawn(async move |cx| {
        let hits = task.await;
        cx.update(|cx| {
            let found = cx.default_global::<Found>();
            if found.words == words && !hits.is_empty() {
                found.hits = hits;
                cx.refresh_windows();
            }
        });
    })
    .detach();
    Vec::new()
}

#[cfg(test)]
mod tests {
    #[test]
    fn plain_words_only() {
        assert_eq!(super::words("CRDT sync by:mirelle #8863"), ["crdt", "sync"]);
        assert!(super::words("a ok").is_empty());
        assert_eq!(super::words("go api"), ["go", "api"]);
    }
}

//! Related discussions: other Hacker News stories whose titles share a
//! story's most telling words, looked up once per session through
//! Algolia. Threads about the very same link are left to `discussed`.

use std::collections::HashMap;

use gpui_kit::{App, BorrowAppContext as _, Global};
use hn_api::algolia::{SearchQuery, SearchTag};
use hn_api::{Item, ItemId};

use super::AppState;
use super::discussed::{Earlier, key};

/// Related stories shown at most.
const SHOWN: usize = 5;

/// Words that say nothing about what a title is about.
const STOP: &[&str] = &[
    "the", "and", "for", "with", "that", "this", "from", "your", "you", "are", "how", "why", "what", "when", "who", "into", "about", "over", "than", "then", "its", "it's", "our",
    "not", "can", "now", "new", "all", "any", "has", "have", "was", "were", "will", "just", "more", "most", "use", "using", "used", "show", "ask", "tell", "launch", "yc", "one",
    "two", "via", "out", "get", "got", "make", "made", "like", "only", "also", "back", "here", "there",
];

/// What each story turned up; `None` while it is being looked up.
#[derive(Default)]
pub struct Related(HashMap<ItemId, Option<Vec<Earlier>>>);

impl Global for Related {}

/// The title's telling words, longest first, at most `n`.
pub fn words(title: &str, n: usize) -> Vec<String> {
    let title =
        title.split_once(':').filter(|(head, _)| matches!(head.trim().to_lowercase().as_str(), "show hn" | "ask hn" | "tell hn" | "launch hn")).map_or(title, |(_, rest)| rest);
    let mut words: Vec<String> = title
        .split(|c: char| !(c.is_alphanumeric() || c == '+' || c == '#'))
        .map(str::to_lowercase)
        .filter(|w| w.chars().count() >= 3 && !STOP.contains(&w.as_str()) && !w.chars().all(|c| c.is_ascii_digit()))
        .collect();
    words.dedup();
    let mut seen = std::collections::HashSet::new();
    words.retain(|w| seen.insert(w.clone()));
    words.sort_by_key(|w| std::cmp::Reverse(w.chars().count()));
    words.truncate(n);
    words
}

/// Stories related to `item`, once known; `None` while looking, for a post
/// without a title, or when there are none.
pub fn of(item: &Item, cx: &mut App) -> Option<Vec<Earlier>> {
    let known = cx.try_global::<Related>().and_then(|r| r.0.get(&item.id).cloned());
    match known {
        Some(found) => found.filter(|all| !all.is_empty()),
        None => {
            look_up(item, cx);
            None
        }
    }
}

fn look_up(item: &Item, cx: &mut App) {
    let (id, link) = (item.id, item.url.as_deref().and_then(key));
    cx.update_default_global::<Related, _>(|r, _| r.0.insert(id, None));
    // The most telling word is often a name (the product's own); the
    // second search leaves it out, to find the wider subject.
    let all = words(item.title(), 3);
    let (three, two) = (all.clone(), all.iter().skip(1).cloned().collect::<Vec<_>>());
    if two.len() < 2 {
        return cx.update_default_global::<Related, _>(|r, _| drop(r.0.insert(id, Some(Vec::new()))));
    }
    let query = |words: &[String]| SearchQuery::new(words.join(" ")).tag(SearchTag::Story).per_page(30);
    let (first, second) = (AppState::hub(cx).search(query(&three)), AppState::hub(cx).search(query(&two)));
    cx.spawn(async move |cx| {
        let mut hits = first.await.map(|f| f.hits).unwrap_or_default();
        hits.extend(second.await.map(|f| f.hits).unwrap_or_default());
        let mut found: Vec<Earlier> = hits
            .into_iter()
            .filter(|hit| link.is_none() || hit.url.as_deref().and_then(key) != link)
            .filter_map(|hit| {
                let id = hit.id()?;
                Some(Earlier { id, title: hit.title.clone()?, points: hit.points.unwrap_or(0), comments: hit.num_comments.unwrap_or(0), time: hit.created_at_i })
            })
            .filter(|e| e.id != id && e.comments > 0)
            .collect();
        found.sort_by_key(|e| (std::cmp::Reverse(e.points), e.id));
        found.dedup_by_key(|e| e.id);
        found.truncate(SHOWN);
        cx.update(|cx| cx.update_default_global::<Related, _>(|r, _| r.0.insert(id, Some(found))));
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::words;

    #[test]
    fn keeps_the_telling_words() {
        assert_eq!(words("Show HN: Driftwood – a local-first notes app that syncs over plain files", 3), ["driftwood", "local", "first"]);
        assert_eq!(words("Ask HN: How do you keep a side project alive?", 2), ["project", "alive"]);
        assert!(words("Show HN: It", 3).is_empty());
    }
}

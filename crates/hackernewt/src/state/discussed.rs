//! Previously discussed: other Hacker News threads about the same link.
//! A story's URL is looked up once per session through Algolia's URL
//! search, keeping only exact matches (same host and path, `www.` and a
//! trailing slash aside), most points first.

use std::collections::HashMap;

use gpui_kit::{App, BorrowAppContext as _, Global};
use hn_api::algolia::{SearchQuery, SearchTag};
use hn_api::{Item, ItemId};

use super::AppState;

/// An earlier thread about the same link.
#[derive(Debug, Clone, PartialEq)]
pub struct Earlier {
    pub id: ItemId,
    pub title: String,
    pub points: i64,
    pub comments: i64,
    pub time: i64,
}

/// What each link turned up; `None` while it is being looked up.
#[derive(Default)]
pub struct Discussed(HashMap<String, Option<Vec<Earlier>>>);

impl Global for Discussed {}

/// A link as compared: `host/path?query`, without `www.`, the scheme or a
/// trailing slash. `None` for anything but a web page.
pub fn key(url: &str) -> Option<String> {
    let url = url::Url::parse(url).ok()?;
    let host = url.host_str()?.trim_start_matches("www.");
    let path = url.path().trim_end_matches('/');
    let query = url.query().map(|q| format!("?{q}")).unwrap_or_default();
    matches!(url.scheme(), "http" | "https").then(|| format!("{host}{path}{query}").to_lowercase())
}

/// Other threads about `item`'s link, once they are known; `None` while
/// looking, for a post without a link, or when there are none.
pub fn of(item: &Item, cx: &mut App) -> Option<Vec<Earlier>> {
    let link = key(item.url.as_deref()?)?;
    let known = cx.try_global::<Discussed>().and_then(|d| d.0.get(&link).cloned());
    match known {
        Some(found) => found.map(|all| all.into_iter().filter(|e| e.id != item.id).collect::<Vec<_>>()).filter(|all| !all.is_empty()),
        None => {
            look_up(link, cx);
            None
        }
    }
}

fn look_up(link: String, cx: &mut App) {
    cx.update_default_global::<Discussed, _>(|d, _| d.0.insert(link.clone(), None));
    // Algolia splits the text into words; the exact match is checked here.
    let text = link.split('?').next().unwrap_or_default().to_string();
    let search = AppState::hub(cx).search(SearchQuery::new(text).tag(SearchTag::Story).in_urls().per_page(50));
    cx.spawn(async move |cx| {
        let found = search.await;
        cx.update(|cx| {
            let mut earlier: Vec<Earlier> = found
                .map(|found| found.hits)
                .unwrap_or_default()
                .into_iter()
                .filter(|hit| hit.url.as_deref().and_then(key).as_deref() == Some(link.as_str()))
                .filter_map(|hit| {
                    Some(Earlier {
                        id: hit.id()?,
                        title: hit.title.clone().unwrap_or_default(),
                        points: hit.points.unwrap_or(0),
                        comments: hit.num_comments.unwrap_or(0),
                        time: hit.created_at_i,
                    })
                })
                .collect();
            earlier.sort_by_key(|e| std::cmp::Reverse(e.points));
            cx.update_default_global::<Discussed, _>(|d, _| d.0.insert(link, Some(earlier)));
        });
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::key;

    #[test]
    fn compares_links_loosely() {
        assert_eq!(key("https://www.Example.com/a/"), Some("example.com/a".into()));
        assert_eq!(key("http://example.com/a"), key("https://example.com/a/"));
        assert_ne!(key("https://youtube.com/watch?v=1"), key("https://youtube.com/watch?v=2"));
        assert_eq!(key("mailto:a@b.c"), None);
    }
}

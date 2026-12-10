//! Algolia search answered from items on hand: the same URL the app sends,
//! answered with the same JSON shape. Demo mode's fixture answers every
//! search this way, and the app searches its cache with it while offline.

use std::cmp::Reverse;
use std::collections::HashMap;

use crate::algolia::{SearchHit, SearchResponse};
use crate::model::{Item, ItemId, ItemKind};

/// Answer an Algolia search URL from `items` (ties keep their order);
/// `by_id` finds a comment's story.
pub fn answer(url: &str, items: &[Item], by_id: &HashMap<ItemId, Item>) -> SearchResponse {
    let parsed = url::Url::parse(url).ok();
    let param = |key: &str| parsed.as_ref().and_then(|u| u.query_pairs().find(|(k, _)| k == key).map(|(_, v)| v.into_owned()));
    let by_date = parsed.as_ref().is_some_and(|u| u.path().ends_with("search_by_date"));
    let query = param("query").unwrap_or_default();
    let words: Vec<String> = query.to_lowercase().split_whitespace().map(String::from).collect();
    let in_urls = param("restrictSearchableAttributes").as_deref() == Some("url");
    let wanted = param("tags").map(|t| groups(&t)).unwrap_or_default();
    let (since, until) = times(param("numericFilters").as_deref().unwrap_or_default());
    let page: usize = param("page").and_then(|p| p.parse().ok()).unwrap_or(0);
    let per_page: usize = param("hitsPerPage").and_then(|p| p.parse().ok()).unwrap_or(20).max(1);

    let mut found: Vec<&Item> = items
        .iter()
        .filter(|item| item.is_visible() && (since..until).contains(&item.time))
        .filter(|item| {
            let tags = tags(item, by_id);
            wanted.iter().all(|group| group.iter().any(|t| tags.contains(t)))
        })
        .filter(|item| {
            let haystack = if in_urls { item.url.clone().unwrap_or_default() } else { searchable(item) }.to_lowercase();
            words.iter().all(|w| haystack.contains(w.as_str()))
        })
        .collect();
    if by_date {
        found.sort_by_key(|item| Reverse(item.time));
    } else {
        let in_title = |item: &Item| words.iter().all(|w| item.title().to_lowercase().contains(w.as_str()));
        found.sort_by_key(|item| (!in_title(item), Reverse(item.score), Reverse(item.time)));
    }
    let total = found.len();
    let hits = found.into_iter().skip(page * per_page).take(per_page).map(|item| hit(item, by_id)).collect();
    SearchResponse { hits, total: total as u64, page: page as u32, pages: total.div_ceil(per_page) as u32, processing_ms: 1, query }
}

/// The `created_at_i>=` and `created_at_i<` bounds in `numericFilters`.
fn times(filters: &str) -> (i64, i64) {
    let (mut since, mut until) = (i64::MIN, i64::MAX);
    for filter in filters.split(',') {
        if let Some(n) = filter.strip_prefix("created_at_i>=").and_then(|n| n.parse().ok()) {
            since = n;
        } else if let Some(n) = filter.strip_prefix("created_at_i<").and_then(|n| n.parse().ok()) {
            until = n;
        }
    }
    (since, until)
}

/// Algolia's `tags` filter as groups that must all match, each satisfied by
/// any one of its tags: `(story,comment),author_pg`.
pub(crate) fn groups(tags: &str) -> Vec<Vec<String>> {
    let (mut groups, mut group, mut word, mut inside) = (Vec::new(), Vec::new(), String::new(), false);
    for c in tags.chars().chain([',']) {
        match c {
            '(' => inside = true,
            ')' => inside = false,
            ',' => {
                if !word.is_empty() {
                    group.push(std::mem::take(&mut word));
                }
                if !inside && !group.is_empty() {
                    groups.push(std::mem::take(&mut group));
                }
            }
            c => word.push(c),
        }
    }
    groups
}

fn searchable(item: &Item) -> String {
    [item.title(), item.text.as_deref().unwrap_or_default(), item.url.as_deref().unwrap_or_default(), item.author()].join(" ")
}

/// Algolia's `_tags` for an item, `story_<id>` naming the story it is in.
fn tags(item: &Item, by_id: &HashMap<ItemId, Item>) -> Vec<String> {
    let kind = match item.kind {
        ItemKind::Story => "story",
        ItemKind::Comment => "comment",
        ItemKind::Job => "job",
        ItemKind::Poll => "poll",
        ItemKind::Pollopt => "pollopt",
    };
    let mut tags = vec![kind.to_string(), format!("author_{}", item.author()), format!("story_{}", root(item, by_id).id)];
    if item.title().starts_with("Ask HN") {
        tags.push("ask_hn".into());
    }
    if item.title().starts_with("Show HN") {
        tags.push("show_hn".into());
    }
    // Here a story "made the front page" with a hundred points or more.
    if item.kind == ItemKind::Story && item.score >= 100 {
        tags.push("front_page".into());
    }
    tags
}

fn hit(item: &Item, by_id: &HashMap<ItemId, Item>) -> SearchHit {
    let story = root(item, by_id);
    let comment = item.is_comment();
    SearchHit {
        object_id: item.id.to_string(),
        title: (!comment).then(|| item.title().to_string()),
        url: if comment { None } else { item.url.clone() },
        author: item.by.clone(),
        points: (!comment).then_some(item.score),
        story_text: if comment { None } else { item.text.clone() },
        comment_text: if comment { item.text.clone() } else { None },
        num_comments: (!comment).then_some(item.descendants),
        story_id: Some(story.id),
        story_title: comment.then(|| story.title().to_string()),
        parent_id: item.parent,
        created_at_i: item.time,
        tags: tags(item, by_id),
    }
}

/// The story `item` belongs to (itself for a story).
fn root<'a>(mut item: &'a Item, by_id: &'a HashMap<ItemId, Item>) -> &'a Item {
    while let Some(parent) = item.parent.and_then(|id| by_id.get(&id)) {
        item = parent;
    }
    item
}

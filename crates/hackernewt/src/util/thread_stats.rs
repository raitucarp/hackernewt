//! A thread at a glance: who talked most, which comments drew the most
//! replies, when it was busiest, how deep it went, the words that keep
//! coming up, and the links people shared in it (see `ui::thread_glance`).

use std::collections::HashMap;
use std::sync::LazyLock;

use hn_api::{Item, ItemId};
use regex::Regex;

static HREF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)href="([^"]+)""#).unwrap());

/// Hours charted after the story was posted.
pub const HOURS: usize = 24;

/// A comment that drew many replies.
#[derive(Debug, Clone, PartialEq)]
pub struct Drew {
    pub id: ItemId,
    pub by: String,
    /// Replies under it, at every level.
    pub replies: usize,
    pub start: String,
}

/// A link shared in the comments, first by `by` in comment `id`.
#[derive(Debug, Clone, PartialEq)]
pub struct Shared {
    pub url: String,
    pub id: ItemId,
    pub by: String,
    /// How many comments linked it.
    pub times: usize,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Glance {
    pub comments: usize,
    pub people: usize,
    /// The five who wrote the most, with how many comments.
    pub busiest: Vec<(String, usize)>,
    /// The three comments with the most replies under them.
    pub drew: Vec<Drew>,
    /// Comments in each hour after the story was posted.
    pub hours: Vec<usize>,
    /// The busiest hour (from 0) and its count.
    pub peak: Option<(usize, usize)>,
    /// The longest chain of replies, counting from a top comment as 1.
    pub deepest: usize,
    pub links: Vec<Shared>,
    /// The words used in the most comments (see `top_words`).
    pub words: Vec<(String, usize)>,
}

/// `comments` in reading order (parents before their replies), as
/// `panels::center::thread_tree::walk` gives them.
pub fn of(root: &Item, comments: &[&Item]) -> Glance {
    let shown: Vec<&Item> = comments.iter().copied().filter(|c| !c.deleted && !c.dead).collect();
    let mut by: HashMap<&str, usize> = HashMap::new();
    let mut depth: HashMap<ItemId, usize> = HashMap::from([(root.id, 0)]);
    let mut under: HashMap<ItemId, usize> = HashMap::new();
    let mut hours = vec![0; HOURS];
    for c in &shown {
        *by.entry(c.author()).or_default() += 1;
        let d = c.parent.and_then(|p| depth.get(&p)).map_or(1, |d| d + 1);
        depth.insert(c.id, d);
        if let Some(h) = usize::try_from((c.time - root.time).max(0) / 3600).ok().filter(|h| *h < HOURS) {
            hours[h] += 1;
        }
    }
    for c in shown.iter().rev() {
        let mine = under.get(&c.id).copied().unwrap_or_default();
        if let Some(parent) = c.parent {
            *under.entry(parent).or_default() += mine + 1;
        }
    }
    let mut busiest: Vec<(String, usize)> = by.iter().map(|(name, n)| (name.to_string(), *n)).collect();
    busiest.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    busiest.truncate(5);
    let mut drew: Vec<Drew> =
        shown.iter().filter_map(|c| under.get(&c.id).filter(|n| **n > 0).map(|n| Drew { id: c.id, by: c.author().to_string(), replies: *n, start: start(c) })).collect();
    drew.sort_by_key(|d| std::cmp::Reverse(d.replies));
    drew.truncate(3);
    let peak = hours.iter().enumerate().max_by_key(|(h, n)| (**n, std::cmp::Reverse(*h))).filter(|(_, n)| **n > 0).map(|(h, n)| (h, *n));
    let last = hours.iter().rposition(|n| *n > 0).map_or(0, |h| h + 1);
    hours.truncate(last.clamp(6, HOURS));
    let plain: Vec<String> = shown.iter().map(|c| crate::util::html::plain(c.text.as_deref().unwrap_or_default())).collect();
    let words = super::top_words::top(plain.iter().map(String::as_str), 8);
    let deepest = depth.values().copied().max().unwrap_or_default();
    Glance { comments: shown.len(), people: by.len(), busiest, drew, hours, peak, deepest, links: links(&shown), words }
}

fn start(c: &Item) -> String {
    let text = crate::util::html::plain(c.text.as_deref().unwrap_or_default());
    let mut out: String = text.chars().take(100).collect();
    if text.chars().count() > 100 {
        out.push('…');
    }
    out
}

/// Every web link in `comments`, once each, in the order first shared.
pub fn links(comments: &[&Item]) -> Vec<Shared> {
    let mut out: Vec<Shared> = Vec::new();
    for c in comments {
        let mut seen = Vec::new();
        for cap in HREF.captures_iter(c.text.as_deref().unwrap_or_default()) {
            let url = html_escape::decode_html_entities(&cap[1]).to_string();
            if !url.starts_with("http") || seen.contains(&url) {
                continue;
            }
            match out.iter_mut().find(|s| s.url == url) {
                Some(s) => s.times += 1,
                None => out.push(Shared { url: url.clone(), id: c.id, by: c.author().to_string(), times: 1 }),
            }
            seen.push(url);
        }
    }
    out
}

#[cfg(test)]
#[path = "thread_stats_tests.rs"]
mod tests;

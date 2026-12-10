//! The fixture file as people write it: stories with nested comments and
//! relative times ("3h"), turned into the flat items and users the API
//! serves. Ids of comments, kids, comment counts, karma and `submitted`
//! are all worked out here, so the file holds only what a person reads.

use std::collections::HashMap;

use serde::Deserialize;

use crate::model::{Item, ItemId, ItemKind, User};

#[derive(Debug, Deserialize)]
pub(super) struct Source {
    #[serde(default)]
    pub users: Vec<SourceUser>,
    pub stories: Vec<SourceStory>,
    /// Link previews by page URL.
    #[serde(default)]
    pub previews: HashMap<String, SourcePreview>,
    /// Site icons by host, as files next to the fixture.
    #[serde(default)]
    pub icons: HashMap<String, String>,
    /// Any other URL answered with this JSON as is (the release check).
    #[serde(default)]
    pub json: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub(super) struct SourceUser {
    pub id: String,
    pub karma: Option<i64>,
    /// How long ago the account was made, e.g. "7y".
    pub joined: Option<String>,
    pub about: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct SourceStory {
    pub id: ItemId,
    #[serde(rename = "type", default)]
    pub kind: ItemKind,
    pub by: String,
    pub ago: String,
    pub title: String,
    pub url: Option<String>,
    pub text: Option<String>,
    #[serde(default)]
    pub score: i64,
    #[serde(default)]
    pub comments: Vec<SourceComment>,
    /// The comment count to show when it is more than the comments
    /// written out (a busy thread whose first few are given).
    #[serde(default)]
    pub descendants: Option<i64>,
    /// An older story: found by search (past front pages, earlier
    /// discussions) but left out of the feeds.
    #[serde(default)]
    pub archive: bool,
    /// A poll's options, in order.
    #[serde(default)]
    pub options: Vec<SourceOption>,
}

#[derive(Debug, Deserialize)]
pub(super) struct SourceOption {
    pub text: String,
    pub score: i64,
}

#[derive(Debug, Deserialize)]
pub(super) struct SourceComment {
    pub by: String,
    pub ago: String,
    pub text: String,
    #[serde(default)]
    pub replies: Vec<SourceComment>,
}

#[derive(Debug, Deserialize)]
pub(super) struct SourcePreview {
    pub title: String,
    pub description: Option<String>,
    /// An image file next to the fixture.
    pub image: Option<String>,
    pub site: Option<String>,
    /// An HTML file next to the fixture: the page's body, for reading mode.
    pub article: Option<String>,
}

/// Seconds in "45s", "20m", "3h", "2d", "5w" or "7y".
pub(super) fn seconds(ago: &str) -> Result<i64, String> {
    let ago = ago.trim();
    let split = ago.find(|c: char| !c.is_ascii_digit()).ok_or_else(|| format!("no unit in {ago:?}"))?;
    let n: i64 = ago[..split].parse().map_err(|_| format!("no number in {ago:?}"))?;
    let unit = match &ago[split..] {
        "s" => 1,
        "m" => 60,
        "h" => 3600,
        "d" => 86_400,
        "w" => 7 * 86_400,
        "y" => 365 * 86_400,
        other => return Err(format!("unknown unit {other:?} in {ago:?}")),
    };
    Ok(n * unit)
}

/// Flatten the stories into items, `now` being the moment the fixture loads.
pub(super) fn items(stories: &[SourceStory], now: i64) -> Result<Vec<Item>, String> {
    let mut out = Vec::new();
    let mut next = stories.iter().map(|s| s.id).max().unwrap_or(0) + 1;
    for story in stories {
        let time = now - seconds(&story.ago)?;
        let at = out.len();
        out.push(Item {
            id: story.id,
            kind: story.kind,
            by: Some(story.by.clone()),
            time,
            title: Some(story.title.clone()),
            url: story.url.clone(),
            text: story.text.clone(),
            score: story.score,
            ..Item::default()
        });
        for option in &story.options {
            out[at].parts.push(next);
            let text = Some(option.text.clone());
            out.push(Item { id: next, kind: ItemKind::Pollopt, by: Some(story.by.clone()), time, text, score: option.score, poll: Some(story.id), ..Item::default() });
            next += 1;
        }
        let options = story.options.len();
        let kids = comments(&story.comments, story.id, time, now, &mut next, &mut out)?;
        let written = (out.len() - at - 1 - options) as i64;
        out[at].descendants = story.descendants.map_or(written, |n| n.max(written));
        out[at].kids = kids;
    }
    Ok(out)
}

/// Push `list` (and their replies) under `parent`; returns their ids.
fn comments(list: &[SourceComment], parent: ItemId, parent_time: i64, now: i64, next: &mut ItemId, out: &mut Vec<Item>) -> Result<Vec<ItemId>, String> {
    let mut ids = Vec::new();
    for comment in list {
        let id = *next;
        *next += 1;
        // A reply never comes before what it answers.
        let time = (now - seconds(&comment.ago)?).max(parent_time + 60).min(now);
        let at = out.len();
        out.push(Item { id, kind: ItemKind::Comment, by: Some(comment.by.clone()), time, text: Some(comment.text.clone()), parent: Some(parent), ..Item::default() });
        out[at].kids = comments(&comment.replies, id, time, now, next, out)?;
        ids.push(id);
    }
    Ok(ids)
}

/// Every author and listed user, with karma, age and posts filled in.
pub(super) fn users(listed: &[SourceUser], items: &[Item], now: i64) -> Result<HashMap<String, User>, String> {
    let mut users: HashMap<String, User> = HashMap::new();
    for item in items {
        let name = item.author().to_string();
        users.entry(name.clone()).or_insert_with(|| User { created: now - seed(&name, 2, 14) * 365 * 86_400, karma: seed(&name, 120, 9_800), ..user(&name) });
    }
    for listed in listed {
        let entry = users.entry(listed.id.clone()).or_insert_with(|| user(&listed.id));
        if let Some(karma) = listed.karma {
            entry.karma = karma;
        }
        if let Some(joined) = &listed.joined {
            entry.created = now - seconds(joined)?;
        }
        entry.about.clone_from(&listed.about);
    }
    let mut posts: Vec<&Item> = items.iter().collect();
    posts.sort_by_key(|item| std::cmp::Reverse(item.time));
    for post in posts {
        if let Some(user) = users.get_mut(post.author()) {
            user.submitted.push(post.id);
        }
    }
    Ok(users)
}

fn user(name: &str) -> User {
    User { id: name.to_string(), ..User::default() }
}

/// A stable number in `lo..hi` for `name`, so made-up values never change.
fn seed(name: &str, lo: i64, hi: i64) -> i64 {
    let hash = name.bytes().fold(7u64, |h, b| h.wrapping_mul(31).wrapping_add(u64::from(b)));
    lo + (hash % (hi - lo) as u64) as i64
}

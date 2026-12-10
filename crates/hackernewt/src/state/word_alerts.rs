//! Word alerts: words (a product's name, say) to watch for in new comments
//! anywhere on Hacker News. Every few minutes each word is searched for in
//! comments posted since the last look; ones holding it as a whole word
//! become mentions, listed in Settings and announced: a system
//! notification while HackerNewt is in the background, a toast while it is
//! in front. Clicking either opens the comment in its thread.

use std::time::Duration;

use gpui_kit::{App, BorrowAppContext as _, Global, SystemNotification};
use hn_api::ItemId;
use hn_api::algolia::{SearchHit, SearchQuery, SearchSort, SearchTag};
use serde::{Deserialize, Serialize};

use super::{AppState, Route};

const KEY: &str = "word_alerts";
const TAG: &str = "mention-";
const EVERY: Duration = Duration::from_secs(5 * 60);
/// Mentions kept, newest first.
const KEPT: usize = 30;
/// More new mentions than this arrive as one notification.
const MOST: usize = 3;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mention {
    pub id: ItemId,
    pub word: String,
    pub by: String,
    pub story: String,
    pub text: String,
    pub time: i64,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct WordAlerts {
    pub words: Vec<String>,
    pub found: Vec<Mention>,
    /// Comments up to here were looked at.
    pub seen: i64,
}

impl Global for WordAlerts {}

pub fn get(cx: &App) -> &WordAlerts {
    cx.global::<WordAlerts>()
}

/// Add a word; says what happened. The search starts from now.
pub fn add(text: &str, cx: &mut App) -> Option<String> {
    let word = text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    if word.is_empty() {
        return None;
    }
    let added = !get(cx).words.contains(&word);
    change(cx, |a| {
        if added {
            a.words.push(word.clone());
            a.seen = a.seen.max(hn_cache::now() - 3600);
        }
    });
    Some(if added {
        format!("Watching new comments for \u{201c}{word}\u{201d}")
    } else {
        format!("\u{201c}{word}\u{201d} is already watched")
    })
}

pub fn remove(word: &str, cx: &mut App) {
    change(cx, |a| a.words.retain(|w| w != word));
}

pub fn clear_found(cx: &mut App) {
    change(cx, |a| a.found.clear());
}

/// Where clicking a mention's notification goes.
pub fn route(tag: &str) -> Option<Route> {
    tag.strip_prefix(TAG).and_then(|id| id.parse().ok()).map(Route::Item)
}

fn change(cx: &mut App, edit: impl FnOnce(&mut WordAlerts)) {
    cx.update_global::<WordAlerts, _>(|a, _| edit(a));
    cx.refresh_windows();
    if crate::demo::get(cx).is_some() {
        return;
    }
    if let Err(err) = AppState::hub(cx).store().set_setting(KEY, get(cx)) {
        log::warn!("could not save word alerts: {err}");
    }
}

pub fn init(cx: &mut App) {
    cx.set_global::<WordAlerts>(AppState::hub(cx).store().setting(KEY).unwrap_or_default());
    if crate::demo::get(cx).is_some() {
        return;
    }
    cx.spawn(async move |cx| {
        cx.background_executor().timer(Duration::from_secs(60)).await;
        loop {
            let (words, since) = cx.update(|cx| (get(cx).words.clone(), get(cx).seen));
            let now = hn_cache::now();
            let mut found = Vec::new();
            for word in &words {
                let query = SearchQuery::new(word.clone()).tag(SearchTag::Comment).exact().since(since.max(now - 86_400)).sort(SearchSort::Date).per_page(50);
                let search = cx.update(|cx| AppState::hub(cx).search(query));
                found.extend(search.await.map(|r| r.hits).unwrap_or_default().iter().filter_map(|hit| mention(hit, word)));
                cx.background_executor().timer(Duration::from_secs(2)).await;
            }
            if !words.is_empty() {
                cx.update(|cx| record(found, now, cx));
            }
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

/// `hit` as a mention of `word`, if it holds it as a whole word.
pub fn mention(hit: &SearchHit, word: &str) -> Option<Mention> {
    let text = crate::util::html::plain(hit.comment_text.as_deref()?);
    let id = hit.id()?;
    super::filters::has_words(&text, word).then(|| Mention {
        id,
        word: word.to_string(),
        by: hit.author.clone().unwrap_or_default(),
        story: hit.story_title.clone().unwrap_or_default(),
        text,
        time: hit.created_at_i,
    })
}

/// Keep the new mentions and announce them.
fn record(found: Vec<Mention>, now: i64, cx: &mut App) {
    let known: Vec<ItemId> = get(cx).found.iter().map(|m| m.id).collect();
    let mut fresh: Vec<Mention> = found.into_iter().filter(|m| !known.contains(&m.id)).collect();
    fresh.sort_by_key(|m| (std::cmp::Reverse(m.time), m.id));
    fresh.dedup_by_key(|m| m.id);
    change(cx, |a| {
        a.seen = now;
        a.found.splice(0..0, fresh.iter().cloned());
        a.found.truncate(KEPT);
    });
    if fresh.is_empty() {
        return;
    }
    log::info!("word alerts: {} new mentions", fresh.len());
    if cx.active_window().is_some() {
        let first = &fresh[0];
        crate::ui::toast::show(format!("{} mentioned \u{201c}{}\u{201d} in {}", first.by, first.word, first.story), None, cx);
        return;
    }
    for note in compose(&fresh) {
        crate::state::quiet::show(note, ("mention", "mentions"), cx);
    }
}

/// The notifications for `fresh` (newest first): one each, or a summary.
fn compose(fresh: &[Mention]) -> Vec<SystemNotification> {
    if fresh.len() > MOST {
        let body = format!("Newest: {} in {}", fresh[0].by, fresh[0].story);
        return vec![SystemNotification {
            tag: format!("{TAG}{}", fresh[0].id).into(),
            title: format!("{} new mentions", fresh.len()).into(),
            body: body.into(),
            actions: Vec::new(),
        }];
    }
    fresh
        .iter()
        .rev()
        .map(|m| SystemNotification {
            tag: format!("{TAG}{}", m.id).into(),
            title: format!("{} mentioned \u{201c}{}\u{201d}", m.by, m.word).into(),
            body: format!("{}: {}", m.story, m.text.chars().take(140).collect::<String>()).into(),
            actions: Vec::new(),
        })
        .collect()
}

/// Demo mode: `"word_alerts": { "words": [...], "found": [mentions, "time" as seconds ago] }`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(mut alerts) = app.get("word_alerts").and_then(|v| serde_json::from_value::<WordAlerts>(v.clone()).ok()) else { return };
    alerts.found.iter_mut().for_each(|m| m.time = hn_cache::now() - m.time);
    cx.set_global(alerts);
}

#[cfg(test)]
mod tests;

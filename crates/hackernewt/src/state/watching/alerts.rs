//! System notifications when a story you watch gets new comments, shown
//! while HackerNewt is in the background (in front, the count on the
//! Watching row says it). Clicking one opens the story; several stories
//! at once become one summary that opens the Watching page.

use gpui_kit::{App, SystemNotification};
use hn_api::{Item, ItemId};

use crate::state::{AppState, Route, prefs};

/// More stories with news than this arrive as one summary.
const MOST: usize = 3;
const SUMMARY: &str = "watching";
const STORY: &str = "watch-";

/// Where clicking a notification with `tag` goes, if it is one of these.
pub fn route(tag: &str) -> Option<Route> {
    if tag == SUMMARY {
        return Some(Route::Watching);
    }
    tag.strip_prefix(STORY).and_then(|id| id.parse().ok()).map(Route::Item)
}

/// Notify about `news` (story ids and how many new comments) unless
/// notifications are off or a HackerNewt window is in front.
pub(super) fn announce(news: Vec<(ItemId, i64)>, cx: &mut App) {
    if news.is_empty() || !prefs::get(cx).notify_watching || cx.active_window().is_some() {
        return;
    }
    let store = AppState::items(cx).read(cx);
    let mut stories: Vec<(Item, i64)> = news.into_iter().filter_map(|(id, n)| Some((store.get(id).filter(|s| s.is_visible())?.clone(), n))).collect();
    stories.sort_by_key(|(story, n)| std::cmp::Reverse((*n, story.id)));
    log::info!("watching: notifying about new comments on {} stories", stories.len());
    for note in compose(&stories) {
        crate::state::quiet::show(note, ("watched story", "watched stories"), cx);
    }
}

fn comments(n: i64) -> String {
    if n == 1 {
        "1 new comment".into()
    } else {
        format!("{} new comments", crate::util::format::compact(n))
    }
}

fn title(story: &Item) -> &str {
    story.title.as_deref().unwrap_or_default()
}

/// The notifications for `stories` (most news first), least first so the
/// busiest ends up on top.
fn compose(stories: &[(Item, i64)]) -> Vec<SystemNotification> {
    if let (true, Some((top, n))) = (stories.len() > MOST, stories.first()) {
        let body = format!("Busiest: {} ({}). Open Watching to read them.", title(top), comments(*n));
        let head = format!("New comments on {} stories you watch", stories.len());
        return vec![SystemNotification { tag: SUMMARY.into(), title: head.into(), body: body.into(), actions: Vec::new() }];
    }
    stories
        .iter()
        .rev()
        .map(|(story, n)| SystemNotification {
            tag: format!("{STORY}{}", story.id).into(),
            title: format!("{} on a story you watch", comments(*n)).into(),
            body: title(story).to_string().into(),
            actions: Vec::new(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn story(id: ItemId, title: &str) -> (Item, i64) {
        (Item { id, title: Some(title.into()), ..Item::default() }, id as i64)
    }

    #[test]
    fn a_few_stories_one_each_busiest_on_top() {
        let notes = compose(&[story(3, "Kettle"), story(1, "Ask HN: Tea?")]);
        assert_eq!(notes.iter().map(|n| n.tag.to_string()).collect::<Vec<_>>(), ["watch-1", "watch-3"]);
        assert_eq!(notes[0].title.as_ref(), "1 new comment on a story you watch");
        assert_eq!(notes[1].title.as_ref(), "3 new comments on a story you watch");
        assert_eq!(notes[1].body.as_ref(), "Kettle");
    }

    #[test]
    fn many_stories_one_summary() {
        let stories: Vec<(Item, i64)> = (1..=5).rev().map(|id| story(id, &format!("Story {id}"))).collect();
        let notes = compose(&stories);
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].title.as_ref(), "New comments on 5 stories you watch");
        assert_eq!(notes[0].body.as_ref(), "Busiest: Story 5 (5 new comments). Open Watching to read them.");
    }

    #[test]
    fn tags_lead_to_the_story_or_the_page() {
        assert_eq!(route("watch-42"), Some(Route::Item(42)));
        assert_eq!(route("watching"), Some(Route::Watching));
        assert_eq!(route("follow-42"), None);
    }
}

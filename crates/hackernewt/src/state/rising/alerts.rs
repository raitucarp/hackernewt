//! The notifications Rising alerts show. One per story, newest on top;
//! more than a few at once become one summary that opens Rising.

use gpui_kit::{App, SystemNotification};
use hn_api::Item;

use crate::state::Route;
use crate::util::format;

/// More climbing stories than this arrive as one summary.
const MOST: usize = 3;
const SUMMARY: &str = "rising";
const STORY: &str = "rising-";

/// Where clicking a notification with `tag` goes, if it is one of these.
pub fn route(tag: &str) -> Option<Route> {
    if tag == SUMMARY {
        return Some(Route::Rising);
    }
    tag.strip_prefix(STORY).and_then(|id| id.parse().ok()).map(Route::Item)
}

pub(super) fn announce(found: &[(Item, i64)], cx: &mut App) {
    if found.is_empty() {
        return;
    }
    log::info!("rising: notifying about {} climbing stories", found.len());
    for note in compose(found) {
        crate::state::quiet::show(note, ("rising story", "rising stories"), cx);
    }
}

fn gained(n: i64) -> String {
    format!("+{} points in the last hour", format::compact(n))
}

fn title(story: &Item) -> String {
    story.title.clone().unwrap_or_default()
}

/// The notifications for `found` (fastest first), slowest first so the
/// fastest ends up on top.
fn compose(found: &[(Item, i64)]) -> Vec<SystemNotification> {
    if let (true, Some((top, gain))) = (found.len() > MOST, found.first()) {
        let body = format!("Fastest: {} ({}). Open Rising to see them all.", title(top), gained(*gain));
        return vec![SystemNotification { tag: SUMMARY.into(), title: format!("{} stories are climbing fast", found.len()).into(), body: body.into(), actions: Vec::new() }];
    }
    found
        .iter()
        .rev()
        .map(|(story, gain)| SystemNotification {
            tag: format!("{STORY}{}", story.id).into(),
            title: format!("Climbing fast: {}", gained(*gain)).into(),
            body: title(story).into(),
            actions: Vec::new(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn story(id: u64, title: &str) -> Item {
        Item { id, title: Some(title.into()), ..Item::default() }
    }

    #[test]
    fn a_few_stories_one_each_fastest_on_top() {
        let notes = compose(&[(story(1, "Pebble"), 120), (story(2, "Kelp"), 60)]);
        assert_eq!(notes.iter().map(|n| n.tag.to_string()).collect::<Vec<_>>(), ["rising-2", "rising-1"]);
        assert_eq!(notes[1].title.as_ref(), "Climbing fast: +120 points in the last hour");
        assert_eq!(notes[1].body.as_ref(), "Pebble");
    }

    #[test]
    fn many_stories_one_summary() {
        let found: Vec<(Item, i64)> = (1..=5).map(|id| (story(id, &format!("S{id}")), 100 - id as i64)).collect();
        let notes = compose(&found);
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].title.as_ref(), "5 stories are climbing fast");
        assert_eq!(notes[0].body.as_ref(), "Fastest: S1 (+99 points in the last hour). Open Rising to see them all.");
    }

    #[test]
    fn tags_lead_to_the_story_or_rising() {
        assert_eq!(route("rising-42"), Some(Route::Item(42)));
        assert_eq!(route("rising"), Some(Route::Rising));
        assert_eq!(route("follow-42"), None);
    }
}

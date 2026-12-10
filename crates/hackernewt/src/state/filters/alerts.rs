//! System notifications for new stories you highlighted, while HackerNewt
//! is in the background. New stories come from the live stream of changed
//! items (newer ids than any seen before); the first batch only sets the
//! mark. Clicking one opens the story; more than a few at once become one
//! summary that opens New stories.

use gpui_kit::{App, SystemNotification};
use hn_api::{Item, ItemId, StoryList};

use super::{highlight, muted};
use crate::state::{AppState, LiveEvent, Route, prefs};

/// More stories than this arrive as one summary.
const MOST: usize = 3;
const SUMMARY: &str = "highlights";
const STORY: &str = "highlight-";

/// Where clicking a notification with `tag` goes, if it is one of these.
pub fn route(tag: &str) -> Option<Route> {
    if tag == SUMMARY {
        return Some(Route::Feed(StoryList::New));
    }
    tag.strip_prefix(STORY).and_then(|id| id.parse().ok()).map(Route::Item)
}

pub(super) fn init(cx: &mut App) {
    let mut newest: Option<ItemId> = None;
    cx.subscribe(&AppState::live(cx), move |_, event: &LiveEvent, cx| {
        let LiveEvent::Items(ids) = event else { return };
        let Some(&top) = ids.iter().max() else { return };
        let fresh: Vec<ItemId> = match newest {
            Some(mark) => ids.iter().copied().filter(|id| *id > mark).collect(),
            None => Vec::new(),
        };
        newest = Some(newest.map_or(top, |mark| mark.max(top)));
        let quiet = !prefs::get(cx).notify_highlights || super::lists(cx).highlight.is_empty() || cx.active_window().is_some();
        if fresh.is_empty() || quiet {
            return;
        }
        let hub = AppState::hub(cx).clone();
        cx.spawn(async move |cx| {
            let items = hub.items(fresh).await;
            cx.update(|cx| {
                let found: Vec<(Item, String)> =
                    items.into_iter().filter(|i| i.is_visible() && !muted(i, cx)).filter_map(|i| Some((highlight(&i, cx)?, i))).map(|(why, i)| (i, why)).collect();
                if !found.is_empty() {
                    log::info!("highlights: notifying about {} new stories", found.len());
                }
                for note in compose(&found) {
                    crate::state::quiet::show(note, ("highlighted story", "highlighted stories"), cx);
                }
            });
        })
        .detach();
    })
    .detach();
}

/// The notifications for `found` (story and why), oldest first so the
/// newest ends up on top.
fn compose(found: &[(Item, String)]) -> Vec<SystemNotification> {
    if found.len() > MOST {
        let mut why: Vec<&str> = found.iter().map(|(_, w)| w.as_str()).collect();
        why.sort_unstable();
        why.dedup();
        let body = format!("Matching {}. Open New stories to see them.", why.join(", "));
        return vec![SystemNotification { tag: SUMMARY.into(), title: format!("{} new highlighted stories", found.len()).into(), body: body.into(), actions: Vec::new() }];
    }
    let mut sorted: Vec<&(Item, String)> = found.iter().collect();
    sorted.sort_by_key(|(item, _)| item.id);
    sorted
        .into_iter()
        .map(|(item, why)| SystemNotification {
            tag: format!("{STORY}{}", item.id).into(),
            title: format!("New story matching {why}").into(),
            body: item.title.clone().unwrap_or_default().into(),
            actions: Vec::new(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn story(id: ItemId) -> (Item, String) {
        (Item { id, title: Some(format!("Story {id}")), ..Item::default() }, if id.is_multiple_of(2) { "rust".into() } else { "example.com".into() })
    }

    #[test]
    fn one_each_newest_on_top() {
        let notes = compose(&[story(12), story(11)]);
        assert_eq!(notes.iter().map(|n| n.tag.to_string()).collect::<Vec<_>>(), ["highlight-11", "highlight-12"]);
        assert_eq!(notes[1].title.as_ref(), "New story matching rust");
        assert_eq!(notes[1].body.as_ref(), "Story 12");
    }

    #[test]
    fn many_become_a_summary() {
        let notes = compose(&(1..=4).map(story).collect::<Vec<_>>());
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].title.as_ref(), "4 new highlighted stories");
        assert_eq!(notes[0].body.as_ref(), "Matching example.com, rust. Open New stories to see them.");
        assert_eq!(route("highlights"), Some(Route::Feed(StoryList::New)));
        assert_eq!(route("highlight-7"), Some(Route::Item(7)));
    }
}

//! System notifications for new replies, shown while HackerNewt is in the
//! background. Clicking one brings the window forward and opens the reply;
//! several at once become one summary that opens the Inbox.

use gpui_kit::{App, SystemNotification};
use hn_api::{Item, ItemId};
use hn_sync::Replies;

use crate::state::{AppState, Route, prefs};
use crate::util::html;

/// More new replies than this arrive as one summary.
const MOST: usize = 3;
const SUMMARY: &str = "inbox";
const REPLY: &str = "reply-";

pub(super) fn init(cx: &mut App) {
    cx.on_system_notification_response(|response, cx| {
        // The quiet-hours summary only brings HackerNewt forward; a saved
        // search's runs in the search box.
        if response.tag.as_ref() == crate::state::quiet::SUMMARY || crate::state::search_alerts::open(&response.tag, cx) || crate::state::search_digest::open(&response.tag, cx) {
            cx.activate(true);
            return;
        }
        let route = crate::state::follows::alerts::route(&response.tag)
            .or_else(|| crate::state::rising::alerts::route(&response.tag))
            .or_else(|| crate::state::watching::alerts::route(&response.tag))
            .or_else(|| crate::state::filters::alerts::route(&response.tag))
            .or_else(|| crate::state::progress::route(&response.tag))
            .or_else(|| crate::state::digest::route(&response.tag))
            .or_else(|| crate::state::weekly::route(&response.tag, cx))
            .or_else(|| crate::state::followups::route(&response.tag))
            .or_else(|| crate::state::reminders::route(&response.tag))
            .or_else(|| crate::state::read_by_alert::route(&response.tag))
            .or_else(|| crate::state::streak_nudge::route(&response.tag))
            .or_else(|| crate::state::catch_up_alert::route(&response.tag, cx))
            .or_else(|| crate::state::word_alerts::route(&response.tag))
            .or_else(|| crate::state::revisit_digest::route(&response.tag))
            .unwrap_or_else(|| response.tag.strip_prefix(REPLY).and_then(|id| id.parse().ok()).map_or(Route::Inbox, Route::Item));
        cx.activate(true);
        if let Some(window) = cx.windows().first() {
            let _ = window.update(cx, |_, window, _| window.activate_window());
        }
        AppState::go(route, cx);
    });
}

/// Notify about `news` (reply ids, newest first) unless notifications are
/// off or a HackerNewt window is in front, where the Inbox badge shows them.
pub(super) fn announce(name: &str, news: &[ItemId], found: &Replies, cx: &mut App) {
    if news.is_empty() || !prefs::get(cx).notify_replies || cx.active_window().is_some() {
        return;
    }
    let replies: Vec<&Item> = news.iter().filter_map(|id| found.replies.iter().find(|reply| reply.id == *id)).collect();
    let notes = compose(name, &replies, |id| found.posts.iter().find(|post| post.id == id));
    log::info!("inbox: notifying about {} new replies", replies.len());
    for note in notes {
        crate::state::quiet::show(note, ("reply", "replies"), cx);
    }
}

/// The notifications for `replies` (newest first), oldest first so the
/// newest ends up on top.
fn compose<'a>(name: &str, replies: &[&Item], parent: impl Fn(ItemId) -> Option<&'a Item>) -> Vec<SystemNotification> {
    if replies.len() > MOST {
        let body = format!("To @{name}'s posts. Open the Inbox to read them.");
        return vec![SystemNotification { tag: SUMMARY.into(), title: format!("{} new replies", replies.len()).into(), body: body.into(), actions: Vec::new() }];
    }
    replies
        .iter()
        .rev()
        .map(|reply| {
            let what = match reply.parent.and_then(&parent) {
                Some(post) if !post.is_comment() => "story",
                _ => "comment",
            };
            let body = html::excerpt(reply.text.as_deref().unwrap_or_default(), 180);
            SystemNotification {
                tag: format!("{REPLY}{}", reply.id).into(),
                title: format!("{} replied to your {what}", reply.author()).into(),
                body: body.into(),
                actions: Vec::new(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(id: ItemId, parent: ItemId) -> Item {
        Item { id, parent: Some(parent), by: Some(format!("user{id}")), text: Some(format!("reply <i>{id}</i>")), ..Item::default() }
    }

    #[test]
    fn a_few_replies_one_each_oldest_first() {
        let story = Item { id: 1, title: Some("My story".into()), ..Item::default() };
        let (a, b) = (reply(11, 1), reply(12, 5));
        let notes = compose("me", &[&b, &a], |id| (id == 1).then_some(&story));
        assert_eq!(notes.iter().map(|n| n.tag.to_string()).collect::<Vec<_>>(), ["reply-11", "reply-12"]);
        assert_eq!(notes[0].title.as_ref(), "user11 replied to your story");
        assert_eq!(notes[1].title.as_ref(), "user12 replied to your comment");
        assert_eq!(notes[0].body.as_ref(), "reply 11");
    }

    #[test]
    fn many_replies_one_summary() {
        let replies: Vec<Item> = (0..5).map(|id| reply(id, 1)).collect();
        let refs: Vec<&Item> = replies.iter().collect();
        let notes = compose("me", &refs, |_| None);
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].tag.as_ref(), SUMMARY);
        assert_eq!(notes[0].title.as_ref(), "5 new replies");
    }
}

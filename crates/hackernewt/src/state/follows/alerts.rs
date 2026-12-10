//! System notifications when someone you follow posts, shown while
//! HackerNewt is in the background (in front, the count on the Following
//! row says it). Clicking one opens the post; several at once become one
//! summary that opens the Following page.

use gpui_kit::{App, SystemNotification};
use hn_api::{Item, ItemId};

use crate::state::{AppState, Route, prefs};
use crate::util::html;

/// More new posts than this arrive as one summary.
const MOST: usize = 3;
const SUMMARY: &str = "following";
const POST: &str = "follow-";

/// Where clicking a notification with `tag` goes, if it is one of these.
pub fn route(tag: &str) -> Option<Route> {
    if tag == SUMMARY {
        return Some(Route::Following);
    }
    tag.strip_prefix(POST).and_then(|id| id.parse().ok()).map(Route::Item)
}

/// Notify about `news` (post ids) unless notifications are off or a
/// HackerNewt window is in front.
pub(super) fn announce(news: Vec<ItemId>, cx: &mut App) {
    if news.is_empty() || !prefs::get(cx).notify_follows || cx.active_window().is_some() {
        return;
    }
    let hub = AppState::hub(cx).clone();
    cx.spawn(async move |cx| {
        let mut posts: Vec<Item> = hub.items(news).await.into_iter().filter(|item| item.is_visible()).collect();
        posts.sort_unstable_by_key(|post| std::cmp::Reverse(post.id));
        cx.update(|cx| {
            log::info!("following: notifying about {} new posts", posts.len());
            for note in compose(&posts) {
                crate::state::quiet::show(note, ("new post", "new posts"), cx);
            }
        });
    })
    .detach();
}

/// The notifications for `posts` (newest first), oldest first so the
/// newest ends up on top.
fn compose(posts: &[Item]) -> Vec<SystemNotification> {
    if posts.len() > MOST {
        let mut names: Vec<&str> = posts.iter().map(|post| post.author()).collect();
        names.dedup();
        names.sort_unstable();
        names.dedup();
        let body = format!("From {}. Open the Following page to read them.", names.join(", "));
        return vec![SystemNotification { tag: SUMMARY.into(), title: format!("{} new posts from people you follow", posts.len()).into(), body: body.into(), actions: Vec::new() }];
    }
    posts
        .iter()
        .rev()
        .map(|post| {
            let (title, body) = match post.title.as_deref().filter(|t| !t.is_empty()) {
                Some(story) => (format!("{} posted a story", post.author()), story.to_string()),
                None => (format!("{} commented", post.author()), html::excerpt(post.text.as_deref().unwrap_or_default(), 180)),
            };
            SystemNotification { tag: format!("{POST}{}", post.id).into(), title: title.into(), body: body.into(), actions: Vec::new() }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn post(id: ItemId, by: &str, title: Option<&str>) -> Item {
        Item { id, by: Some(by.into()), title: title.map(Into::into), text: Some(format!("a <i>reply</i> {id}")), ..Item::default() }
    }

    #[test]
    fn a_few_posts_one_each_oldest_first() {
        let notes = compose(&[post(12, "ann", None), post(11, "bo", Some("Show HN: Kettle"))]);
        assert_eq!(notes.iter().map(|n| n.tag.to_string()).collect::<Vec<_>>(), ["follow-11", "follow-12"]);
        assert_eq!(notes[0].title.as_ref(), "bo posted a story");
        assert_eq!(notes[0].body.as_ref(), "Show HN: Kettle");
        assert_eq!(notes[1].title.as_ref(), "ann commented");
        assert_eq!(notes[1].body.as_ref(), "a reply 12");
    }

    #[test]
    fn many_posts_one_summary() {
        let posts: Vec<Item> = (0..5).map(|id| post(id, if id % 2 == 0 { "ann" } else { "bo" }, None)).collect();
        let notes = compose(&posts);
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].title.as_ref(), "5 new posts from people you follow");
        assert_eq!(notes[0].body.as_ref(), "From ann, bo. Open the Following page to read them.");
    }

    #[test]
    fn tags_lead_to_the_post_or_the_page() {
        assert_eq!(route("follow-42"), Some(Route::Item(42)));
        assert_eq!(route("following"), Some(Route::Following));
        assert_eq!(route("reply-42"), None);
    }
}

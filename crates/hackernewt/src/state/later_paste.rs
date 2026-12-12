//! Read later from the clipboard: a Hacker News link copied anywhere (a
//! chat, an email, a browser) goes into Read later with one click on its
//! page, Ctrl+V there, or the command palette. The link may be a story's
//! or a comment's; a comment queues its story. A story already queued
//! stays where it is.

use gpui_kit::App;
use gpui_kit::component::WindowExt as _;
use hn_api::{Item, ItemId};

use super::{AppState, read_later};

/// The item a pasted text points to: a Hacker News item link
/// (`news.ycombinator.com/item?id=…`, with or without `https://`), or a
/// bare id.
pub fn item_id(text: &str) -> Option<ItemId> {
    let text = text.trim();
    if let Ok(id) = text.parse::<ItemId>() {
        return Some(id);
    }
    let link = url::Url::parse(text).or_else(|_| url::Url::parse(&format!("https://{text}"))).ok()?;
    let host = link.host_str().unwrap_or_default().trim_start_matches("www.");
    if host != "news.ycombinator.com" || link.path() != "/item" {
        return None;
    }
    link.query_pairs().find(|(k, _)| k == "id").and_then(|(_, v)| v.parse().ok())
}

/// Queue `story`, unless it already is; says which.
fn queue(story: &Item, cx: &mut App) -> String {
    if read_later::queued(story.id, cx) {
        return format!("Already in Read later: {}", story.title());
    }
    read_later::toggle(story, cx)
}

/// A message in the window you're in.
fn say(text: String, cx: &mut App) {
    if let Some(window) = cx.active_window() {
        let _ = window.update(cx, |_, window, cx| window.push_notification(text, cx));
    }
}

/// Read the clipboard and queue the story its link points to.
pub fn paste(cx: &mut App) {
    let text = cx.read_from_clipboard().and_then(|c| c.text()).unwrap_or_default();
    let Some(id) = item_id(&text) else {
        say("No Hacker News link on the clipboard".into(), cx);
        return;
    };
    let hub = AppState::hub(cx).clone();
    cx.spawn(async move |cx| {
        let mut item = hub.items(vec![id]).await.into_iter().next();
        // A comment's link: climb to its story.
        for _ in 0..64 {
            let Some(parent) = item.as_ref().and_then(|i| i.parent) else { break };
            item = hub.items(vec![parent]).await.into_iter().next();
        }
        cx.update(|cx| {
            let said = match item {
                Some(story) if story.title.is_some() => {
                    AppState::items(cx).update(cx, |store, cx| store.insert(vec![story.clone()], cx));
                    queue(&story, cx)
                }
                _ => "Couldn't find that story on Hacker News".to_string(),
            };
            say(said, cx);
        });
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::item_id;

    #[test]
    fn finds_the_item_in_a_link() {
        assert_eq!(item_id("https://news.ycombinator.com/item?id=8863"), Some(8863));
        assert_eq!(item_id(" news.ycombinator.com/item?id=1 "), Some(1));
        assert_eq!(item_id("https://news.ycombinator.com/item?id=42&p=2"), Some(42));
        assert_eq!(item_id("47100013"), Some(47_100_013));
        assert_eq!(item_id("https://example.com/item?id=5"), None);
        assert_eq!(item_id("https://news.ycombinator.com/user?id=pg"), None);
    }
}

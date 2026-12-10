//! Filter saved posts: a box in the Saved bar keeps the bookmarks whose
//! title, text, author, link, your note or your tags (as `#tag`) holds
//! every word typed, within
//! the collection shown.

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, Subscription, Window, div, px};
use hn_api::Item;

use super::saved::SavedView;
use crate::state::collections::Bookmark;
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::util::html;

/// The filter box, and the subscription that redraws the page as it changes.
pub(super) fn input(window: &mut Window, cx: &mut Context<SavedView>) -> (Entity<InputState>, Subscription) {
    let input = cx.new(|cx| InputState::new(window, cx).placeholder("Filter saved posts…"));
    let sub = cx.subscribe(&input, |_, _, event: &InputEvent, cx| {
        if matches!(event, InputEvent::Change) {
            cx.notify();
        }
    });
    (input, sub)
}

/// The lowercased words typed.
pub(super) fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_lowercase).collect()
}

/// Whether every word is in the bookmark's title or author, your note, or
/// the loaded item's text or link.
pub(super) fn matches(words: &[String], mark: &Bookmark, item: Option<&Item>, note: Option<&str>, tags: &[String]) -> bool {
    if words.is_empty() {
        return true;
    }
    let tags: Vec<String> = tags.iter().map(|t| format!("#{t}")).collect();
    let mut hay = format!("{} {} {} {}", mark.title, mark.by, note.unwrap_or_default(), tags.join(" "));
    if let Some(item) = item {
        let text = item.text.as_deref().map(html::plain).unwrap_or_default();
        hay = format!("{hay} {} {} {text} {}", item.title(), item.author(), item.url.as_deref().unwrap_or_default());
    }
    let hay = hay.to_lowercase();
    words.iter().all(|w| hay.contains(w.as_str()))
}

/// The box, for the Saved bar.
pub(super) fn field(input: &Entity<InputState>, p: &Palette) -> AnyElement {
    div()
        .id("saved-find")
        .flex_none()
        .w(px(230.))
        .h(px(30.))
        .rounded_full()
        .bg(if p.dark { p.surface } else { p.surface_sunken })
        .border_1()
        .border_color(p.border)
        .child(Input::new(input).appearance(false).cleanable(true).prefix(div().pl(px(10.)).child(glyph(AppIcon::Search, 13., p.muted))).h(px(28.)))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_must_match() {
        let mark = Bookmark { id: 1, added: 0, title: "Show HN: Driftwood".into(), by: "mirelle".into() };
        let item: Item = serde_json::from_str(
            r#"{"id": 1, "type": "story", "by": "mirelle", "title": "Show HN: Driftwood", "url": "https://driftwood.app", "text": "<p>Plain <i>Markdown</i> files"}"#,
        )
        .unwrap();
        assert!(matches(&words(""), &mark, None, None, &[]));
        assert!(matches(&words("DRIFT mirelle"), &mark, None, None, &[]));
        assert!(!matches(&words("markdown"), &mark, None, None, &[]));
        assert!(matches(&words("markdown driftwood.app"), &mark, Some(&item), None, &[]));
        assert!(!matches(&words("markdown rust"), &mark, Some(&item), None, &[]));
        assert!(matches(&words("train"), &mark, None, Some("Read on the train"), &[]));
        assert!(matches(&words("#sync"), &mark, None, None, &["sync".into()]));
    }
}

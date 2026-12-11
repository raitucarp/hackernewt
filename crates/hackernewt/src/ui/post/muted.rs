//! A folded comment: one quiet line saying why (a mute rule, read on your
//! last visit, a conversation you muted, a reply of a few words, or one
//! holding a fold word), with
//! Show to read it anyway (for this session; a muted conversation's
//! replies come back with it).

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, SharedString, div, px};
use hn_api::Item;

use crate::state::filters;
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

pub(super) fn line(item: &Item, key: &str, why: String, p: &Palette) -> AnyElement {
    folded(item, key, format!("Hidden comment · muted {why}"), AppIcon::EyeOff, p)
}

/// A comment you read on your last visit: who wrote it and how it starts.
pub(super) fn read_line(item: &Item, key: &str, p: &Palette) -> AnyElement {
    let start: String = crate::util::html::plain(item.text.as_deref().unwrap_or_default()).chars().take(90).collect();
    folded(item, key, format!("Read · {} · {start}", item.author()), AppIcon::Check, p)
}

/// The first comment of a conversation you muted; its replies are hidden.
pub(super) fn chain_line(item: &Item, key: &str, p: &Palette) -> AnyElement {
    let start: String = crate::util::html::plain(item.text.as_deref().unwrap_or_default()).chars().take(90).collect();
    folded(item, key, format!("Muted conversation · {} · {start}", item.author()), AppIcon::Shield, p)
}

/// A comment holding a fold word (see `state::fold_words`).
pub(super) fn word_line(item: &Item, key: &str, word: &str, p: &Palette) -> AnyElement {
    folded(item, key, format!("Folded · mentions “{word}” · {}", item.author()), AppIcon::Minus, p)
}

/// Words a reply can have and still fold as a one-liner.
const SHORT: usize = 4;

/// A comment of a few words that nobody answered, like "+1" or "Thanks!".
pub(super) fn short(item: &Item) -> bool {
    let text = crate::util::html::plain(item.text.as_deref().unwrap_or_default());
    item.is_comment() && item.kids.is_empty() && !text.trim().is_empty() && text.split_whitespace().count() <= SHORT
}

/// A one-liner: who wrote it and what it says, which is all of it.
pub(super) fn short_line(item: &Item, key: &str, p: &Palette) -> AnyElement {
    let text = crate::util::html::plain(item.text.as_deref().unwrap_or_default());
    folded(item, key, format!("Short reply · {} · {}", item.author(), text.trim()), AppIcon::Minus, p)
}

fn folded(item: &Item, key: &str, label: String, icon: AppIcon, p: &Palette) -> AnyElement {
    let id = item.id;
    div()
        .id(SharedString::from(format!("{key}-muted")))
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(14.))
        .py(px(8.))
        .rounded(px(12.))
        .border_1()
        .border_color(p.hairline)
        .text_xs()
        .text_color(p.subtle)
        .child(glyph(icon, 13., p.subtle))
        .child(div().flex_1().min_w_0().truncate().child(label))
        .child(
            div()
                .id(SharedString::from(format!("{key}-show")))
                .px(px(8.))
                .py(px(2.))
                .rounded_full()
                .text_color(p.ember)
                .cursor_pointer()
                .reach("Show this comment", p)
                .hover(|el| el.bg(p.surface_hover))
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    filters::reveal(id, cx);
                })
                .child("Show"),
        )
        .into_any_element()
}

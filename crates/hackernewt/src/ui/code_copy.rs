//! A Copy button in the corner of every code block in a post, so a
//! command or a snippet goes to the clipboard whole, without selecting.

use std::hash::{DefaultHasher, Hash as _, Hasher as _};

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, SharedString, div, px};

use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

/// The button for a block holding `code`.
pub fn button(code: SharedString, p: &Palette) -> AnyElement {
    let mut hash = DefaultHasher::new();
    code.hash(&mut hash);
    div()
        .id(SharedString::from(format!("code-copy-{:x}", hash.finish())))
        .flex()
        .items_center()
        .gap(px(4.))
        .px(px(8.))
        .py(px(3.))
        .rounded(px(6.))
        .bg(p.surface)
        .border_1()
        .border_color(p.hairline)
        .text_xs()
        .text_color(p.muted)
        .cursor_pointer()
        .hover(|el| el.text_color(p.text).bg(p.surface_hover))
        .reach("Copy this code", p)
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            crate::ui::item_menu::copy(code.to_string(), "code", window, cx);
        })
        .child(glyph(AppIcon::Copy, 12., p.muted))
        .child("Copy")
        .into_any_element()
}

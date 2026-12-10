//! A comment hidden by a mute rule: one quiet line saying why, with Show
//! to read it anyway (for this session).

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, SharedString, div, px};
use hn_api::Item;

use crate::state::filters;
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

pub(super) fn line(item: &Item, key: &str, why: String, p: &Palette) -> AnyElement {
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
        .child(glyph(AppIcon::EyeOff, 13., p.subtle))
        .child(div().flex_1().min_w_0().truncate().child(format!("Hidden comment · muted {why}")))
        .child(
            div()
                .id(SharedString::from(format!("{key}-show")))
                .px(px(8.))
                .py(px(2.))
                .rounded_full()
                .text_color(p.ember)
                .cursor_pointer()
                .reach("Show hidden comment", p)
                .hover(|el| el.bg(p.surface_hover))
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    filters::reveal(id, cx);
                })
                .child("Show"),
        )
        .into_any_element()
}

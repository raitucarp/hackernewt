//! The line of key hints under a keyboard-driven list (the palette and the
//! search results): ↑ ↓ move · Enter open · Esc close.

use gpui_kit::prelude::*;
use gpui_kit::{Div, div, px};

use crate::theme::Palette;

/// One key drawn as a small cap.
pub fn keycap(text: &str, p: &Palette) -> impl IntoElement {
    div().px(px(6.)).h(px(20.)).flex().items_center().rounded(px(5.)).border_1().border_color(p.border).bg(p.surface_sunken).text_xs().text_color(p.muted).child(text.to_string())
}

fn hint(keys: &'static [&'static str], what: &'static str, p: &Palette) -> impl IntoElement {
    div().flex().items_center().gap(px(4.)).children(keys.iter().map(|k| keycap(k, p))).child(div().text_xs().text_color(p.subtle).child(what))
}

/// The hint line: move, open, close. Add more children to the right.
pub fn bar(p: &Palette) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(14.))
        .px(px(16.))
        .py(px(9.))
        .border_t_1()
        .border_color(p.hairline)
        .child(hint(&["↑", "↓"], "move", p))
        .child(hint(&["Enter"], "open", p))
        .child(hint(&["Esc"], "close", p))
}

//! The pieces of the avatar Parts editor: a part chip and a variant tile.

use gpui_kit::prelude::*;
use gpui_kit::{Div, ObjectFit, SharedString, Stateful, div, img, px};

use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

pub(super) fn chip(id: String, text: String, active: bool, p: &Palette) -> Stateful<Div> {
    div()
        .id(SharedString::from(id))
        .px(px(10.))
        .h(px(28.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .cursor_pointer()
        .reach(text.clone(), p)
        .border_1()
        .map(|el| {
            if active {
                el.bg(gradient::with_alpha(p.ember, 0.12)).border_color(p.ember).text_color(p.text)
            } else {
                el.border_color(p.border).text_color(p.muted).hover(|el| el.bg(p.surface_hover))
            }
        })
        .child(text)
}

/// One variant as an avatar tile (`name` empty: the "Any" tile).
pub(super) fn tile(id: String, name: &str, image: Option<std::path::PathBuf>, active: bool, p: &Palette) -> Stateful<Div> {
    let caption = if name.is_empty() { "Any".to_string() } else { name.to_string() };
    let face = div().size(px(52.)).rounded(px(10.)).overflow_hidden().bg(p.surface_hover).flex().items_center().justify_center();
    let face = match image {
        Some(path) => face.child(img(path).size_full().object_fit(ObjectFit::Contain)),
        None if name.is_empty() => face.child(glyph(AppIcon::Dice, 20., p.muted)),
        None => face,
    };
    div()
        .id(SharedString::from(id))
        .w(px(76.))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.))
        .p(px(6.))
        .rounded(px(12.))
        .cursor_pointer()
        .reach(name.to_string(), p)
        .border_1()
        .map(|el| {
            if active {
                el.border_color(p.ember).bg(gradient::with_alpha(p.ember, 0.08))
            } else {
                el.border_color(p.hairline).hover(|el| el.bg(p.surface_hover))
            }
        })
        .child(face)
        .child(div().w_full().text_center().text_xs().text_color(if active { p.text } else { p.muted }).truncate().child(caption))
}

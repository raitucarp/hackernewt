//! The author's credit and the Ko-fi link, shown in the sidebar and in
//! Settings → About.

use gpui_kit::prelude::*;
use gpui_kit::{Div, SharedString, Stateful, div, px};

use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;
use crate::util::browser;

pub const AUTHOR: &str = "@raitucarp";
pub const GITHUB: &str = "https://github.com/raitucarp";
pub const WEBSITE: &str = "https://raitucarp.name";
pub const KOFI: &str = "https://ko-fi.com/raitucarp";

/// Inline text that opens `url`.
pub fn link(id: &'static str, label: impl Into<SharedString>, url: &'static str, p: &Palette) -> Stateful<Div> {
    let label = label.into();
    div()
        .id(id)
        .cursor_pointer()
        .reach_as(gpui_kit::Role::Link, label.clone(), p)
        .text_color(p.text)
        .hover(|el| el.text_color(p.ember).underline())
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            browser::open(url, cx);
        })
        .child(label)
}

/// The warm "Support on Ko-fi" button.
pub fn kofi_button(id: &'static str, p: &Palette) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(7.))
        .px(px(14.))
        .h(px(32.))
        .rounded_full()
        .cursor_pointer()
        .reach("Support on Ko-fi", p)
        .bg(gradient::accent(p, 90.))
        .text_xs()
        .font_weight(gpui_kit::FontWeight::BOLD)
        .text_color(p.on_accent)
        .hover(|el| el.opacity(0.9))
        .on_click(|_, _, cx| browser::open(KOFI, cx))
        .child(glyph(AppIcon::Heart, 14., p.on_accent))
        .child("Support on Ko-fi")
}

/// One quiet line: "Made by @raitucarp · ♥ Support".
pub fn byline(id: &'static str, p: &Palette) -> Div {
    div()
        .flex()
        .items_center()
        .flex_wrap()
        .gap(px(5.))
        .text_xs()
        .text_color(p.subtle)
        .child("Made by")
        .child(link(id, AUTHOR, GITHUB, p).font_weight(gpui_kit::FontWeight::SEMIBOLD))
        .child("·")
        .child(
            div()
                .id(SharedString::from(format!("{id}-kofi")))
                .flex()
                .items_center()
                .gap(px(4.))
                .cursor_pointer()
                .reach("Support on Ko-fi", p)
                .text_color(p.rose)
                .hover(|el| el.underline())
                .on_click(|_, _, cx| {
                    cx.stop_propagation();
                    browser::open(KOFI, cx);
                })
                .child(glyph(AppIcon::Heart, 12., p.rose))
                .child("Support"),
        )
}

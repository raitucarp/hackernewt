//! Typography controls with a live preview.

use gpui_kit::component::select::Select;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};

use super::{FontState, SettingsView, update_typography};
use crate::theme::Palette;
use crate::theme::typography::{DEFAULT_SIZE, MAX_SIZE, MIN_SIZE, Typography};
use crate::ui::icons::AppIcon;
use crate::ui::pill::{icon_pill, pill};

#[path = "font_pairs.rs"]
mod font_pairs;

fn row(label: &'static str, hint: &'static str, control: impl IntoElement, p: &Palette) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(16.))
        .child(
            div()
                .w(px(180.))
                .flex_none()
                .flex()
                .flex_col()
                .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(label))
                .child(div().text_xs().text_color(p.subtle).child(hint)),
        )
        .child(control)
}

fn stepper(size: f32, p: &Palette) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(icon_pill("font-size-down", AppIcon::Minus, "Smaller text", p).on_click(|_, _, cx| update_typography(cx, |t| t.size -= 1.)))
        .child(
            div()
                .w(px(64.))
                .h(px(30.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(9.))
                .bg(p.surface_sunken)
                .border_1()
                .border_color(p.border)
                .text_sm()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(p.text)
                .child(format!("{size:.0} px")),
        )
        .child(icon_pill("font-size-up", AppIcon::Plus, "Larger text", p).on_click(|_, _, cx| update_typography(cx, |t| t.size += 1.)))
        .child(div().text_xs().text_color(p.subtle).child(format!("{MIN_SIZE:.0}–{MAX_SIZE:.0}")))
}

fn preview(mono: gpui_kit::SharedString, p: &Palette) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .p(px(16.))
        .rounded(px(14.))
        .bg(p.surface)
        .border_1()
        .border_color(p.border)
        .child(div().text_xs().text_color(p.subtle).child("PREVIEW"))
        .child(div().text_lg().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child("Show HN: A newt-sized reader for Hacker News"))
        .child(div().text_sm().text_color(p.muted).child("The quick brown fox jumps over the lazy dog — 0123456789. Comments, karma and time-ago all follow your choice."))
        .child(div().p(px(10.)).rounded(px(8.)).bg(p.surface_sunken).text_sm().text_color(p.text).font_family(mono).child("fn main() { println!(\"hello, newt\"); }"))
}

pub fn typography(ui_font: &FontState, mono_font: &FontState, p: &Palette, cx: &mut Context<SettingsView>) -> AnyElement {
    let size = Typography::get(cx).size;
    let mono = gpui_kit::component::Theme::global(cx).mono_font_family.clone();
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(row("Interface font", "Every label, post and comment", Select::new(ui_font).w(px(320.)).menu_max_h(gpui_kit::rems(22.)), p))
        .child(row("Code font", "Code blocks in posts", Select::new(mono_font).w(px(320.)).menu_max_h(gpui_kit::rems(22.)), p))
        .child(row("Pairings", "Interface, reading and code fonts that go together", font_pairs::pills(p, cx), p))
        .child(row(
            "Text size",
            if cfg!(target_os = "macos") {
                "Scales the whole interface · ⌘= and ⌘- anywhere"
            } else {
                "Scales the whole interface · Ctrl+= and Ctrl+- anywhere"
            },
            div().flex().items_center().gap(px(10.)).child(stepper(size, p)).child(pill("font-reset", "Reset", AppIcon::Refresh, false, p).on_click(cx.listener(
                |this, _, window, cx| {
                    update_typography(cx, |t| *t = Typography { size: DEFAULT_SIZE, ..Typography::default() });
                    let defaults = Typography::default();
                    this.ui_font.update(cx, |s, cx| s.set_selected_value(&defaults.family, window, cx));
                    this.mono_font.update(cx, |s, cx| s.set_selected_value(&defaults.mono, window, cx));
                    this.reading_font.update(cx, |s, cx| s.set_selected_value(&defaults.reading, window, cx));
                },
            ))),
            p,
        ))
        .child(preview(mono, p))
        .into_any_element()
}

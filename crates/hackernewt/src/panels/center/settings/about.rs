//! About: what HackerNewt is, updates, who made it, and how to support it.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div, img, px};

use super::controls::{card, heading};
use super::updates::updates_card;
use crate::assets::LOGO;
use crate::theme::Palette;
use crate::ui::credits::{self, AUTHOR, GITHUB, KOFI, WEBSITE};
use crate::ui::icons::{AppIcon, glyph};

fn link_row(id: &'static str, icon: AppIcon, label: &'static str, text: &'static str, url: &'static str, p: &Palette) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .py(px(10.))
        .child(glyph(icon, 15., p.subtle))
        .child(div().w(px(90.)).text_sm().text_color(p.muted).child(label))
        .child(credits::link(id, text, url, p).text_sm())
        .into_any_element()
}

fn credit(name: &'static str, what: &'static str, p: &Palette) -> AnyElement {
    div().flex().justify_between().py(px(9.)).child(div().text_sm().text_color(p.text).child(name)).child(div().text_xs().text_color(p.subtle).child(what)).into_any_element()
}

pub fn page(p: &Palette, cx: &App) -> AnyElement {
    let hero = div().flex().items_center().gap(px(16.)).pb(px(8.)).child(img(LOGO).size(px(56.)).flex_none()).child(
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(div().text_xl().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child("HackerNewt"))
            .child(div().text_sm().text_color(p.muted).child(format!("Version {} · a real-time Hacker News reader", env!("CARGO_PKG_VERSION")))),
    );
    let support = div()
        .flex()
        .items_center()
        .gap(px(16.))
        .p(px(16.))
        .rounded(px(14.))
        .bg(p.surface)
        .border_1()
        .border_color(p.border)
        .child(glyph(AppIcon::Heart, 26., p.rose))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child("HackerNewt is free and independent."))
                .child(div().text_xs().text_color(p.muted).child("If it saves you time every day, a coffee on Ko-fi keeps it improving.")),
        )
        .child(credits::kofi_button("about-kofi", p).flex_none());
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(hero)
        .child(support)
        .child(heading("Updates", p))
        .child(updates_card(p, cx))
        .child(heading("Made by", p))
        .child(card(
            [
                link_row("about-github", AppIcon::Code, "GitHub", AUTHOR, GITHUB, p),
                link_row("about-site", AppIcon::Globe, "Website", "raitucarp.name", WEBSITE, p),
                link_row("about-kofi-link", AppIcon::Heart, "Ko-fi", "ko-fi.com/raitucarp", KOFI, p),
            ],
            p,
        ))
        .child(heading("Built on", p))
        .child(card(
            [credit("Hacker News API", "Official Firebase API, live via Server-Sent Events", p), credit("DiceBear", "Avatars", p), credit("GPUI", "GPU-accelerated interface", p)],
            p,
        ))
        .child(div().pt(px(8.)).text_xs().text_color(p.subtle).child("MIT licensed. Not affiliated with Y Combinator."))
        .into_any_element()
}

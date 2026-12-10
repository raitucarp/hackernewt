//! "Your shortcuts" in the Shortcuts tab: each command whose keys you can
//! change, its keys now, Change… and (for one you changed) Reset.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px};

use super::super::controls::{card, heading};
use crate::keys_custom;
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

fn chip(label: String, custom: bool, p: &Palette) -> AnyElement {
    div()
        .min_w(px(26.))
        .h(px(24.))
        .px(px(7.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .bg(p.surface)
        .border_1()
        .border_b_2()
        .border_color(if custom { p.ember } else { p.border })
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(p.text)
        .child(label)
        .into_any_element()
}

pub(super) fn section(p: &Palette, cx: &App) -> AnyElement {
    let rows = keys_custom::commands().into_iter().map(|c| {
        let custom = keys_custom::is_custom(c.id, cx);
        let keys: Vec<AnyElement> = keys_custom::keys(c.id, cx)
            .iter()
            .enumerate()
            .flat_map(|(n, key)| {
                let or = (n > 0).then(|| div().text_xs().text_color(p.subtle).child("or").into_any_element());
                or.into_iter().chain(keys_custom::shown(key).into_iter().map(|k| chip(k, custom, p)))
            })
            .collect();
        let id = c.id;
        let where_ = if c.reading { "While reading" } else { "Anywhere" };
        let name = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(div().text_sm().text_color(p.text).child(c.label.split(':').next().unwrap_or_default().to_string()))
            .child(div().text_xs().text_color(p.subtle).child(if custom { format!("{where_} · yours") } else { where_.to_string() }));
        let reset =
            custom.then(|| pill(SharedString::from(format!("key-reset-{id}")), "Reset", AppIcon::Resume, false, p).on_click(move |_, _, cx| keys_custom::set(id, None, cx)));
        let change = pill(SharedString::from(format!("key-change-{id}")), "Change…", AppIcon::Pencil, false, p).on_click(move |_, window, cx| {
            if let Some(c) = keys_custom::commands().into_iter().find(|c| c.id == id) {
                crate::ui::key_capture::open(c, window, cx);
            }
        });
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .py(px(8.))
            .child(name)
            .child(div().flex().items_center().gap(px(4.)).children(keys))
            .children(reset)
            .child(change)
            .into_any_element()
    });
    let any_custom = keys_custom::commands().iter().any(|c| keys_custom::is_custom(c.id, cx));
    let all_back = pill("key-reset-all", "Reset all", AppIcon::Resume, false, p).on_click(|_, _, cx| keys_custom::commands().iter().for_each(|c| keys_custom::set(c.id, None, cx)));
    div()
        .child(div().flex().items_center().justify_between().child(heading("Your shortcuts", p)).when(any_custom, |el| el.child(all_back)))
        .child(card(rows, p))
        .child(div().pt(px(6.)).text_xs().text_color(p.subtle).child("A new key replaces a command's keys, and wins over any other use of it."))
        .into_any_element()
}

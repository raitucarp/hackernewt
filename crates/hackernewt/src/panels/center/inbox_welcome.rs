//! The Inbox page before a name is watched, and its one-line notes.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, div, px};

use super::inbox::ask_name;
use crate::state::settings_tab::{self, SettingsTab};
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;

pub(super) fn welcome(p: &Palette) -> AnyElement {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(12.))
        .px(px(32.))
        .child(glyph(AppIcon::Inbox, 36., p.ember))
        .child(div().text_lg().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child("Know when someone replies"))
        .child(div().max_w(px(460.)).text_sm().text_color(p.muted).text_center().child(
            "Hacker News doesn't tell you when someone answers you. HackerNewt can: it watches your newest posts and counts new replies here. \
             Replies are public, so a username is enough; signing in works too.",
        ))
        .child(
            div()
                .flex()
                .gap(px(8.))
                .child(pill("inbox-watch", "Watch a username", AppIcon::Inbox, true, p).on_click(|_, window, cx| ask_name(window, cx)))
                .child(pill("inbox-sign-in", "Sign in", AppIcon::User, false, p).on_click(|_, _, cx| settings_tab::open(SettingsTab::Account, cx))),
        )
        .into_any_element()
}

pub(super) fn note(text: String, p: &Palette) -> AnyElement {
    div().p(px(20.)).text_sm().text_color(p.muted).child(text).into_any_element()
}

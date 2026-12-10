//! What an empty page says while offline, in place of loading placeholders
//! that would never fill: nothing of it is cached yet, it fills in by
//! itself once Hacker News answers, and saved posts are there to read.

use gpui_kit::prelude::*;
use gpui_kit::{App, ClickEvent, Window, div, px};

use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

/// Repaint the view when going offline or back online, and run `back`
/// (to ask again for what failed) when back online.
pub fn follow<V: 'static>(cx: &mut gpui_kit::Context<V>, back: impl Fn(&mut V, &mut gpui_kit::Context<V>) + 'static) -> gpui_kit::Subscription {
    let mut was = AppState::live(cx).read(cx).online;
    cx.observe(&AppState::live(cx), move |this, live, cx| {
        let now = live.read(cx).online;
        if now != was {
            was = now;
            if now {
                back(this, cx);
            }
            cx.notify();
        }
    })
}

/// A panel's waiting line: `waiting` normally, or that `things` show up
/// once Hacker News answers while its stream is offline.
pub fn waiting(status: hn_sync::StreamStatus, waiting: &'static str, things: &'static str) -> gpui_kit::SharedString {
    match status {
        hn_sync::StreamStatus::Offline => format!("Offline. {things} show up here once Hacker News answers.").into(),
        _ => waiting.into(),
    }
}

/// Whether pages should say they're offline instead of loading.
pub fn offline(cx: &App) -> bool {
    !AppState::live(cx).read(cx).online
}

/// "Nothing cached for `what` yet", with a way to saved posts and to check now.
pub fn note(what: &str, p: &Palette) -> impl IntoElement {
    div()
        .id("offline-note")
        .flex()
        .flex_col()
        .items_center()
        .gap(px(10.))
        .mx_auto()
        .mt(px(72.))
        .max_w(px(440.))
        .px(px(24.))
        .text_center()
        .child(glyph(AppIcon::Offline, 30., p.rose))
        .child(div().text_lg().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child(format!("Nothing cached for {what} yet")))
        .child(div().text_sm().text_color(p.muted).child("HackerNewt is offline, so this can't load now. It fills in by itself as soon as Hacker News answers."))
        .child(
            div()
                .flex()
                .gap(px(8.))
                .mt(px(6.))
                .child(button("offline-saved", AppIcon::Bookmark, "Read saved posts", p, |_, _, cx| AppState::go(Route::Saved(None), cx)))
                .child(button("offline-check", AppIcon::Refresh, "Check now", p, |_, _, cx| AppState::hub(cx).check_online())),
        )
}

/// A small rounded button with an icon, as the note uses.
pub fn button(id: &'static str, icon: AppIcon, label: &'static str, p: &Palette, on: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> impl IntoElement {
    let hover = gradient::with_alpha(p.ember, 0.2);
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(14.))
        .h(px(32.))
        .rounded_full()
        .text_sm()
        .text_color(p.text)
        .bg(p.surface_hover)
        .cursor_pointer()
        .reach(label, p)
        .hover(move |el| el.bg(hover))
        .on_click(move |ev, window, cx| {
            cx.stop_propagation();
            on(ev, window, cx);
        })
        .child(glyph(icon, 14., p.ember))
        .child(label)
}

//! The center column's header: back and forward arrows, title, and for
//! feeds the "new stories" pill and live status.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Entity, SharedString, div, px};

#[path = "remind.rs"]
mod remind;

use super::feed::FeedView;
use super::feed_header;
use crate::state::AppState;
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

pub(super) fn bar(title: SharedString, feed: Option<&Entity<FeedView>>, p: &Palette, cx: &mut App) -> Div {
    let p = *p;
    let nav = AppState::nav(cx).read(cx);
    let (can_back, can_forward) = (nav.can_go_back(), nav.can_go_forward());
    let (back_keys, forward_keys) = if cfg!(target_os = "macos") { ("⌘ [", "⌘ ]") } else { ("Alt ←", "Alt →") };
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(10.))
        .h(px(52.))
        .px(px(14.))
        .border_b_1()
        .border_color(p.hairline)
        .when(can_back, |el| {
            el.child(arrow("center-back", false, &p).tooltip(move |window, cx| Tooltip::new(format!("Back · {back_keys}")).build(window, cx)).on_click(|_, _, cx| {
                AppState::nav(cx).update(cx, |nav, cx| nav.back(cx));
            }))
        })
        .when(can_forward, |el| {
            el.child(arrow("center-forward", true, &p).tooltip(move |window, cx| Tooltip::new(format!("Forward · {forward_keys}")).build(window, cx)).on_click(|_, _, cx| {
                AppState::nav(cx).update(cx, |nav, cx| nav.forward(cx));
            }))
        })
        .child(div().text_lg().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child(title))
        .map(|el| match feed {
            Some(feed) => {
                let (pill, status) = feed_header::extras(feed, &p, cx);
                el.child(div().flex_1().flex().justify_center().children(pill)).child(status)
            }
            None => el.child(div().flex_1()),
        })
        .children(remind::button(&p, cx))
        .children(window_button(&p, cx))
        .child(super::split::button(&p, cx))
}

/// On a thread: open it in a window of its own.
fn window_button(p: &Palette, cx: &gpui_kit::App) -> Option<impl IntoElement> {
    let crate::state::Route::Item(id) = AppState::nav(cx).read(cx).current().clone() else { return None };
    let button = round("center-window", "Open in a new window", p).tooltip(|window, cx| Tooltip::new("Open in a new window").build(window, cx));
    Some(button.child(glyph(AppIcon::NewWindow, 15., p.text)).on_click(move |_, _, cx| super::tabs::thread_window::open(id, cx)))
}

/// A round arrow button; `forward` points it right.
fn arrow(id: &'static str, forward: bool, p: &Palette) -> gpui_kit::Stateful<Div> {
    round(id, if forward { "Forward" } else { "Back" }, p).child(if forward { glyph(AppIcon::ChevronRight, 16., p.text) } else { glyph(AppIcon::Back, 16., p.text) })
}

/// A round icon button, without its icon.
fn round(id: &'static str, name: &'static str, p: &Palette) -> gpui_kit::Stateful<Div> {
    div().id(id).size(px(32.)).flex().items_center().justify_center().rounded_full().cursor_pointer().reach(name, p).hover(|el| el.bg(p.surface_hover))
}

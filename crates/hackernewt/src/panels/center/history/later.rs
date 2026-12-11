//! The Read later card on History, under "Your reading": the queue's
//! figures (see `state::later_stats`), each a small tile, and a button
//! that opens the queue.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px};

use crate::state::later_stats::{self, LaterStats};
use crate::state::{AppState, Route, read_later};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;

pub(super) fn card(stats: &LaterStats, p: &Palette) -> Option<AnyElement> {
    if stats.is_empty() {
        return None;
    }
    let mut tiles = vec![tile("later-stat-waiting", stats.waiting.to_string(), "waiting", p), tile("later-stat-read", stats.read.to_string(), "read, still queued", p)];
    tiles.push(tile("later-stat-week", stats.added_week.to_string(), "added this week", p));
    if let Some(days) = stats.oldest {
        tiles.push(tile("later-stat-oldest", later_stats::days(days as f64), "oldest has waited", p));
    }
    if let Some(wait) = stats.wait {
        tiles.push(tile("later-stat-wait", later_stats::days(wait), "average wait before reading", p));
    }
    if stats.due > 0 {
        tiles.push(tile("later-stat-due", stats.due.to_string(), "due by their read-by date", p));
    }
    let open = pill("later-stats-open", "Open Read later", AppIcon::Later, false, p).on_click(|_, _, cx: &mut App| AppState::go(Route::Saved(Some(read_later::ID.into())), cx));
    let card = div()
        .id("later-stats")
        .mx(px(12.))
        .mb(px(12.))
        .p(px(16.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .rounded(px(16.))
        .border_1()
        .border_color(p.border)
        .bg(gradient::panel(p, 160.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(glyph(AppIcon::Later, 15., p.ember))
                .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child("Read later"))
                .child(div().flex_1())
                .child(open),
        )
        .child(div().flex().flex_wrap().gap(px(10.)).children(tiles));
    Some(card.into_any_element())
}

fn tile(id: &'static str, value: String, what: &str, p: &Palette) -> AnyElement {
    div()
        .id(SharedString::from(id))
        .min_w(px(120.))
        .px(px(12.))
        .py(px(8.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .rounded(px(10.))
        .bg(p.surface_sunken)
        .child(div().text_lg().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(value))
        .child(div().text_xs().text_color(p.subtle).child(what.to_string()))
        .into_any_element()
}

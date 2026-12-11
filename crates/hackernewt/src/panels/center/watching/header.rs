//! The top of the Watching page: how many stories you watch and how many
//! have comments you haven't read, and how many came since the last Catch
//! up, with Catch up while some have; the line
//! over each card; the empty note.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, div, px};

use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::util::format;

fn count(watched: usize, fresh: usize, since: Option<(i64, i64)>) -> String {
    let stories = match watched {
        0 => return "You aren't watching any stories yet".to_string(),
        1 => "1 story".to_string(),
        n => format!("{n} stories"),
    };
    let line = match fresh {
        0 => format!("{stories} · nothing new"),
        n => format!("{stories} · {n} with new comments"),
    };
    match since {
        Some((n, at)) => format!("{line} · {n} {} since your last Catch up, {}", format::noun(n as usize, "comment", "comments"), crate::util::time::ago_phrase(at)),
        None => line,
    }
}

pub fn header(watched: usize, fresh: usize, since: Option<(i64, i64)>, p: &Palette) -> AnyElement {
    let badge =
        div().size(px(56.)).flex_none().flex().items_center().justify_center().rounded(px(16.)).bg(gradient::accent_soft(p, 135., 0.22)).child(glyph(AppIcon::EyeOn, 26., p.ember));
    let title = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(div().text_xl().font_weight(gpui_kit::FontWeight::EXTRA_BOLD).text_color(p.text).child("Stories you watch"))
        .child(div().text_sm().text_color(p.muted).child(count(watched, fresh, since)))
        .child(div().text_xs().text_color(p.subtle).child("Checked every 2 minutes. Opening a story marks its comments read."));
    let catch_up = (fresh > 0).then(|| crate::ui::pill::pill("watching-catch-up", "Catch up", AppIcon::Play, true, p).on_click(|_, _, cx| crate::state::catch_up::start(cx)));
    div()
        .flex()
        .items_center()
        .gap(px(14.))
        .px(px(20.))
        .pt(px(18.))
        .pb(px(14.))
        .border_b_1()
        .border_color(p.hairline)
        .child(badge)
        .child(title)
        .children(catch_up)
        .into_any_element()
}

/// "12 new comments", or "Nothing new", over a story's card.
pub fn news(unseen: i64, p: &Palette) -> AnyElement {
    let (text, color) = match unseen {
        0 => ("Nothing new since you read it".to_string(), p.muted),
        1 => ("1 new comment".to_string(), p.ember),
        n => (format!("{} new comments", format::compact(n)), p.ember),
    };
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(6.))
        .text_sm()
        .child(glyph(AppIcon::Comment, 14., color))
        .child(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(if unseen > 0 { p.text } else { p.muted }).child(text))
        .into_any_element()
}

/// Shown when you don't watch any story.
pub fn empty(p: &Palette) -> AnyElement {
    div()
        .px(px(20.))
        .py(px(16.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .text_sm()
        .text_color(p.muted)
        .child("Watch a story to hear about its new comments.")
        .child("Click the eye under any story, or right-click it and choose Watch for new comments.")
        .into_any_element()
}

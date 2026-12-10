//! The top of the Rising page: what it ranks by, how many stories are
//! climbing, and the "Rankings updated" pill. Also the empty-page note.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};

use super::rising::{LIMIT, RisingView};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

fn count(view: &RisingView) -> String {
    match (view.scanned, view.shown.len()) {
        (false, _) => "Reading the score history…".to_string(),
        (true, 0) => "Nothing is climbing right now".to_string(),
        (true, 1) => "1 story climbing".to_string(),
        (true, n) if n == LIMIT => format!("The {n} stories climbing fastest"),
        (true, n) => format!("{n} stories climbing"),
    }
}

fn ranking_pill(cx: &mut Context<RisingView>, p: &Palette) -> AnyElement {
    div()
        .id("rising-ranking")
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .px(px(14.))
        .h(px(30.))
        .rounded_full()
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(p.on_accent)
        .bg(gradient::accent(p, 90.))
        .cursor_pointer()
        .reach("Show the updated rankings", p)
        .hover(|el| el.opacity(0.9))
        .on_click(cx.listener(|this, _, _, cx| this.show_rankings(cx)))
        .child(glyph(AppIcon::Refresh, 13., p.on_accent))
        .child("Rankings updated · show")
        .into_any_element()
}

pub fn header(view: &RisingView, p: &Palette, cx: &mut Context<RisingView>) -> AnyElement {
    let badge =
        div().size(px(56.)).flex_none().flex().items_center().justify_center().rounded(px(16.)).bg(gradient::accent_soft(p, 135., 0.22)).child(glyph(AppIcon::Trend, 26., p.ember));
    let title = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(div().text_xl().font_weight(gpui_kit::FontWeight::EXTRA_BOLD).text_color(p.text).child("Climbing fastest"))
        .child(div().text_sm().text_color(p.muted).child(count(view)))
        .child(div().text_xs().text_color(p.subtle).child("Ranked by points gained in the last hour, as HackerNewt saw them. The list refreshes every 2 minutes."));
    let pill = view.pending.is_some().then(|| ranking_pill(cx, p));
    div().flex().items_center().gap(px(14.)).px(px(20.)).pt(px(18.)).pb(px(14.)).border_b_1().border_color(p.hairline).child(badge).child(title).children(pill).into_any_element()
}

/// "#1 · +132 points in the last hour", over a story's card.
pub fn place(rank: usize, gain: Option<i64>, p: &Palette) -> AnyElement {
    let gained = match gain {
        Some(1) => "+1 point in the last hour".to_string(),
        Some(n) => format!("+{} points in the last hour", crate::util::format::compact(n)),
        None => "Not watched for an hour yet".to_string(),
    };
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(6.))
        .text_sm()
        .child(div().font_weight(gpui_kit::FontWeight::EXTRA_BOLD).text_color(p.ember).child(format!("#{rank}")))
        .child(glyph(AppIcon::Trend, 14., p.ember))
        .child(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(gained))
        .into_any_element()
}

/// Shown when no story gained points in the last hour.
pub fn empty(p: &Palette) -> AnyElement {
    div()
        .px(px(20.))
        .py(px(16.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .text_sm()
        .text_color(p.muted)
        .child("No story has gained points in the last hour yet.")
        .child("HackerNewt learns how stories grow while it runs. Open a feed or two, leave it open, and check back in a few minutes.")
        .into_any_element()
}

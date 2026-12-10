//! A poll's options under the story: each with a bar for its share of the
//! votes, its points, and an arrow to vote (signed in) — the leader lit.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, div, px, relative};
use hn_api::Item;

use super::thread::ThreadView;
use crate::state::account;
use crate::state::settings_tab::{self, SettingsTab};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;
use crate::util::{format, html};

impl ThreadView {
    pub(super) fn poll_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(poll) = self.item(self.id, cx) else { return div().into_any_element() };
        let options: Vec<Item> = poll.parts.iter().filter_map(|id| self.item(*id, cx)).collect();
        if options.is_empty() {
            return div().into_any_element();
        }
        let p = *Palette::get(cx);
        let scores: Vec<i64> = options.iter().map(|o| account::score(o, cx).max(0)).collect();
        let (total, top) = (scores.iter().sum::<i64>(), scores.iter().copied().max().unwrap_or(0));
        let signed_in = account::user(cx).is_some();
        let rows = options.iter().zip(&scores).map(|(option, &score)| {
            let share = if total > 0 { score as f32 / total as f32 } else { 0. };
            let voted = account::voted(option.id, cx);
            line(option, score, share, score == top && top > 0, voted, signed_in, &p)
        });
        let votes = if total == 1 { "1 vote".to_string() } else { format!("{} votes", format::compact(total)) };
        div()
            .mx(px(12.))
            .mb(px(8.))
            .p(px(14.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .rounded(px(16.))
            .border_1()
            .border_color(p.border)
            .bg(gradient::panel(&p, 160.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(glyph(AppIcon::Chart, 15., p.violet))
                    .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child("Poll"))
                    .child(div().flex_1())
                    .child(div().text_xs().text_color(p.subtle).child(format!("{} options · {votes}", options.len()))),
            )
            .children(rows)
            .into_any_element()
    }
}

/// One option: the arrow, then its text over a bar, then its share.
fn line(option: &Item, score: i64, share: f32, leads: bool, voted: bool, signed_in: bool, p: &Palette) -> AnyElement {
    let id = option.id;
    let text = html::plain(option.text.as_deref().unwrap_or_default());
    let tip = match (signed_in, voted) {
        (true, true) => "Take your vote back",
        (true, false) => "Vote for this option",
        (false, _) => "Sign in to vote",
    };
    let ink = if voted { p.on_accent } else { p.violet };
    let arrow = div()
        .id(SharedString::from(format!("poll-vote-{id}")))
        .flex_none()
        .size(px(30.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(9.))
        .border_1()
        .cursor_pointer()
        .map(|el| {
            if voted {
                el.bg(p.violet).border_color(p.violet)
            } else {
                el.border_color(gradient::with_alpha(p.violet, 0.45)).hover(|el| el.bg(gradient::with_alpha(p.violet, 0.1)))
            }
        })
        .reach(format!("{tip}: {text}"), p)
        .tooltip(move |window, cx| Tooltip::new(tip).build(window, cx))
        .on_click(move |_, _, cx| if signed_in { account::toggle_vote(id, cx) } else { settings_tab::open(SettingsTab::Account, cx) })
        .child(glyph(AppIcon::Upvote, 15., ink));
    let bar = div().h(px(6.)).w_full().rounded_full().bg(p.surface_sunken).child(div().h_full().w(relative(share)).rounded_full().bg(if leads {
        p.violet
    } else {
        gradient::with_alpha(p.violet, 0.45)
    }));
    let points = format!("{} {}", format::compact(score), if score == 1 { "point" } else { "points" });
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(4.))
        .py(px(4.))
        .child(arrow)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(5.))
                .child(div().text_sm().text_color(p.text).when(leads, |el| el.font_weight(gpui_kit::FontWeight::SEMIBOLD)).child(text))
                .child(bar),
        )
        .child(
            div()
                .flex_none()
                .w(px(92.))
                .flex()
                .flex_col()
                .items_end()
                .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(if leads { p.violet } else { p.text }).child(format!("{:.0}%", share * 100.)))
                .child(div().text_xs().text_color(p.muted).child(points)),
        )
        .into_any_element()
}

//! A question, laid out like a Q&A site: votes, answers and replies stacked
//! on the left, then the question, the start of its text, and who asked.
//! Answers are the direct replies; once a question has some, its count gets
//! an outline, and a busy one (ten or more) is filled in.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, div, px};
use hn_api::Item;

use super::{byline, title};
use crate::theme::{Palette, gradient};
use crate::util::{format, html};

/// Answers from here on fill the box.
const BUSY: usize = 10;

fn count(n: i64, one: &'static str, many: &'static str, p: &Palette) -> Div {
    div()
        .flex()
        .gap(px(4.))
        .child(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(format::compact(n)))
        .child(div().text_color(p.muted).child(format::noun(n.max(0) as usize, one, many)))
}

fn answers(n: usize, p: &Palette) -> Div {
    let label = format!("{} {}", format::compact(n as i64), format::noun(n, "answer", "answers"));
    let green = p.lagoon;
    let el = div().px(px(6.)).py(px(2.)).rounded(px(5.)).font_weight(gpui_kit::FontWeight::SEMIBOLD);
    match n {
        0 => el.text_color(p.muted).child(label),
        n if n < BUSY => el.border_1().border_color(gradient::with_alpha(green, 0.7)).text_color(green).child(label),
        _ => el.bg(gradient::with_alpha(green, 0.85)).text_color(p.on_accent).child(label),
    }
}

pub fn row(item: &Item, p: &Palette, cx: &mut App) -> AnyElement {
    let stats = div()
        .w(px(96.))
        .flex_none()
        .flex()
        .flex_col()
        .items_end()
        .gap(px(7.))
        .pt(px(2.))
        .text_xs()
        .child(count(item.score, "vote", "votes", p))
        .child(answers(item.kids.len(), p))
        .child(div().text_color(p.subtle).child(format!("{} {}", format::compact(item.descendants), format::noun(item.descendants.max(0) as usize, "reply", "replies"))));
    let excerpt = item.text.as_deref().map(|t| html::excerpt(t, 260)).filter(|t| !t.is_empty());
    let main = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(div().text_lg().line_height(px(24.)).font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(title::question(item.title()).to_string()))
        .when_some(excerpt, |el, text| el.child(div().text_sm().text_color(p.muted).line_clamp(2).child(text)))
        .child(div().flex().justify_end().pt(px(2.)).child(byline(item, "asked", p, cx)));
    div().flex_1().min_w_0().flex().gap(px(16.)).child(stats).child(main).into_any_element()
}

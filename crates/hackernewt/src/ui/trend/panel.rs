//! The story page's trend card: points and comments since the story was
//! posted, each with its total, the last hour's change and its line.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Hsla, div, px};
use hn_api::Item;

use super::model::{Series, Trend, signed};
use super::{HOUR, Spark};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::util::{format, time};

/// `6h ago`, `just now`, or a date for older moments.
fn ago(at: i64) -> String {
    match time::ago(at) {
        now if now == "now" => "just now".into(),
        date if date.contains(' ') => date,
        short => format!("{short} ago"),
    }
}

/// `5h 40m`, `2d 3h`, `12m`.
fn span(secs: i64) -> String {
    let (d, h, m) = (secs / 86_400, secs % 86_400 / 3600, secs % 3600 / 60);
    match (d, h) {
        (0, 0) => format!("{}m", m.max(1)),
        (0, h) if m > 0 => format!("{h}h {m}m"),
        (0, h) => format!("{h}h"),
        (d, 0) => format!("{d}d"),
        (d, h) => format!("{d}d {h}h"),
    }
}

fn chart(label: &'static str, series: &Series, trend: &Trend, ink: Hsla, p: &Palette) -> impl IntoElement {
    let now = hn_cache::now();
    let total = series.last().round() as i64;
    let gain = series.gain(HOUR, now);
    let spark = Spark::new(series.clone(), (trend.start, trend.end), trend.first_seen, ink).size(None, 64.).stroke(2.);
    let axis = |text: String| div().text_xs().text_color(p.subtle).child(text);
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(6.))
        .p(px(12.))
        .rounded(px(12.))
        .bg(gradient::with_alpha(ink, 0.06))
        .border_1()
        .border_color(gradient::with_alpha(ink, 0.22))
        .child(
            div()
                .flex()
                .items_baseline()
                .gap(px(8.))
                .child(div().text_xs().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.muted).child(label))
                .child(div().flex_1())
                .child(div().text_xs().text_color(if gain > 0 { ink } else { p.subtle }).child(format!("{} in the last hour", signed(gain)))),
        )
        .child(div().text_xl().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child(format::compact(total)))
        .child(spark)
        .child(div().flex().justify_between().child(axis(format!("Posted {}", ago(trend.start)))).child(axis(if now - trend.end < 120 {
            "Now".to_string()
        } else {
            ago(trend.end)
        })))
}

/// What the thread says about its front-page history: "On the front page
/// now at #4 · best #2 · there for 3h 10m so far", or "Reached the front
/// page 9h ago · best #1 · stayed 6h".
fn front_line(record: &hn_cache::FrontPage, now: i64) -> String {
    let stayed = span(record.stayed.max(60));
    if record.now(now) {
        format!("On the front page now at #{} · best #{} · there for {stayed} so far", record.rank, record.best)
    } else {
        format!("Reached the front page {} · best #{} · stayed {stayed}", ago(record.first), record.best)
    }
}

/// The trend card for a story page, or `None` when there is no line yet.
pub fn panel(item: &Item, cx: &mut App) -> Option<AnyElement> {
    let trend = super::of(item, cx)?;
    let front = crate::state::front_page::get(item.id, cx).map(|r| front_line(&r, hn_cache::now()));
    let p = *Palette::get(cx);
    let watched = trend.end - trend.first_seen;
    let subtitle = if trend.samples > 1 {
        format!("Watched for {} · {} updates", span(watched), trend.samples)
    } else {
        "One update so far. The line fills in as new counts arrive.".to_string()
    };
    let guessed = trend.guessed_share() > 0.02;
    Some(
        div()
            .mx(px(12.))
            .mb(px(8.))
            .p(px(14.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .rounded(px(16.))
            .border_1()
            .border_color(p.border)
            .bg(gradient::panel(&p, 160.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(glyph(AppIcon::Trend, 15., p.ember))
                    .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child("How this story grew"))
                    .child(div().flex_1())
                    .child(div().text_xs().text_color(p.subtle).child(subtitle)),
            )
            .child(div().flex().gap(px(10.)).child(chart("Points", &trend.points, &trend, p.ember, &p)).child(chart("Comments", &trend.comments, &trend, p.lagoon, &p)))
            .when_some(front, |el, front| {
                el.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(10.))
                        .bg(p.surface_sunken)
                        .text_sm()
                        .text_color(p.text)
                        .child(glyph(AppIcon::Rocket, 14., p.ember))
                        .child(front),
                )
            })
            .when(guessed, |el| {
                el.child(
                    div()
                        .text_xs()
                        .text_color(p.subtle)
                        .child(format!("The dashed start is an estimate: HackerNewt first saw this story {} after it was posted.", span(trend.first_seen - trend.start))),
                )
            })
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use super::{front_line, span};

    #[test]
    fn spans_read_naturally() {
        assert_eq!(span(30), "1m");
        assert_eq!(span(12 * 60), "12m");
        assert_eq!(span(5 * 3600 + 40 * 60), "5h 40m");
        assert_eq!(span(2 * 3600), "2h");
        assert_eq!(span(2 * 86_400 + 3 * 3600 + 5), "2d 3h");
    }

    #[test]
    fn front_page_now() {
        let now = 100_000;
        let on = hn_cache::FrontPage { first: now - 4 * 3600, last: now - 60, best: 2, rank: 4, stayed: 3 * 3600 + 600 };
        assert_eq!(front_line(&on, now), "On the front page now at #4 · best #2 · there for 3h 10m so far");
    }
}

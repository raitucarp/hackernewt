//! How the watched user's karma grew, on their own profile (see
//! `state::karma`): a line over the days recorded and the change since.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div, px};

use crate::state::{inbox, karma};
use crate::theme::Palette;
use crate::ui::trend::{Series, Spark};
use crate::util::{format, time};

/// The chart for `name`, when it is the watched user and two days are known.
pub fn chart(name: &str, p: &Palette, cx: &App) -> Option<AnyElement> {
    if inbox::name(cx).as_deref() != Some(name) {
        return None;
    }
    let days = karma::days(name, cx)?;
    let (first, last) = (days.first().copied()?, days.last().copied()?);
    let change = last.1 - first.1;
    let series = Series(days.iter().map(|(at, karma)| (*at, *karma as f32)).collect());
    let since = time::day_heading(first.0, hn_cache::now());
    let gain = if change >= 0 {
        format!("+{}", format::compact(change))
    } else {
        format!("−{}", format::compact(-change))
    };
    Some(
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .max_w(px(420.))
            .p(px(12.))
            .rounded(px(14.))
            .border_1()
            .border_color(p.border)
            .bg(p.surface)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .text_xs()
                    .child(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child("Karma"))
                    .child(div().text_color(if change >= 0 { p.ember } else { p.muted }).font_weight(gpui_kit::FontWeight::SEMIBOLD).child(gain))
                    .child(div().text_color(p.subtle).child(format!("since {since}"))),
            )
            .child(Spark::new(series, (first.0, last.0), first.0, p.ember).size(None, 44.).zoomed())
            .into_any_element(),
    )
}

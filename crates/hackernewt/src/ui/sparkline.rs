//! A person's last 30 days as a row of thin bars, one a day, today last,
//! with how many posts they made (see `state::activity`); each bar's
//! tooltip gives its day and count, and the line ends with the hour they
//! usually post around, once it stands out. On profiles and hover cards.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px, relative};

use crate::state::activity::{self, DAYS};
use crate::theme::{Palette, gradient};
use crate::util::format::noun;

/// The line for `name` under `scope` (ids stay unique), asking for it when
/// not known yet; nothing until it is.
pub fn view(scope: &str, name: &str, height: f32, p: &Palette, cx: &mut App) -> Option<AnyElement> {
    activity::ensure(name, cx);
    let days = activity::get(name, cx)?;
    let total: u32 = days.iter().map(|n| u32::from(*n)).sum();
    let most = f32::from(days.iter().copied().max().unwrap_or(0).max(1));
    let now = hn_cache::now();
    let bar = |(i, n): (usize, &u16)| {
        let at = now - (DAYS - 1 - i) as i64 * 86_400;
        let tip = format!("{}: {n} {}", crate::util::time::day_heading(at, now), noun(*n as usize, "post", "posts"));
        let fill = if *n == 0 {
            p.hairline
        } else {
            gradient::with_alpha(p.lagoon, 0.45 + 0.55 * f32::from(*n) / most)
        };
        div()
            .id(SharedString::from(format!("{scope}-spark-{name}-{i}")))
            .flex_1()
            .h_full()
            .flex()
            .items_end()
            .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            .child(div().w_full().h(relative((f32::from(*n) / most).max(0.08))).rounded(px(1.5)).bg(fill))
    };
    let mut said = match total {
        0 => "No posts in the last 30 days".to_string(),
        n => format!("{n} {} in the last 30 days", noun(n as usize, "post", "posts")),
    };
    if let Some(hour) = activity::usual(name, cx) {
        said.push_str(&format!(" · usually posts around {hour:02}:00"));
    }
    let line = div().h(px(height)).w(px(DAYS as f32 * 5.)).flex().items_end().gap(px(1.)).children(days.iter().enumerate().map(bar));
    Some(div().flex().items_center().gap(px(10.)).child(line).child(div().text_xs().text_color(p.muted).child(said)).into_any_element())
}

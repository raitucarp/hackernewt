//! "Your year" on History: a square for every day of the last 53 weeks,
//! darker the more stories you opened (see `state::reading_year`), with
//! the month above its first week, the days read and the streaks. A
//! square's tooltip gives its day and count; clicking it lists that day
//! (see `day`). A day with a note of yours (see `state::day_notes`) has a
//! ring and the note in its tooltip; a day off the streak freeze spent
//! keeping a run, a blue one. "Save as image…" keeps it as a PNG (see `year_image`).

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px};
use jiff::civil::Date;
use std::collections::BTreeMap;

use crate::state::reading;
use crate::state::reading_year::{self, WEEKS, Year};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::util::format::noun;

const SQUARE: f32 = 11.;
const GAP: f32 = 3.;

/// The year from History, with the demo's made-up days.
pub(super) fn year(cx: &App) -> Year {
    let mut times: Vec<i64> = reading::history(cx).into_iter().map(|(_, m)| m.at).collect();
    times.extend_from_slice(reading_year::extra(cx));
    reading_year::of(&times, hn_cache::now(), &jiff::tz::TimeZone::system(), crate::state::flags::get(crate::state::flags::STREAK_FREEZE, false, cx))
}

pub(super) fn card(year: &Year, picked: Option<Date>, notes: &BTreeMap<Date, String>, p: &Palette) -> AnyElement {
    let mut said =
        vec![format!("{} {} read on {} {}", year.stories, noun(year.stories as usize, "story", "stories"), year.days_read, noun(year.days_read as usize, "day", "days"))];
    said.push(format!("longest streak {} {}", year.longest, noun(year.longest as usize, "day", "days")));
    if year.current > 1 {
        said.push(format!("{} days in a row now", year.current));
    }
    if !year.frozen.is_empty() {
        said.push(format!("{} {} off kept", year.frozen.len(), noun(year.frozen.len(), "day", "days")));
    }
    let weekdays = div().flex().flex_col().gap(px(GAP)).pt(px(16.)).children(["Mon", "", "Wed", "", "Fri", "", ""].map(|d| label(d, p)));
    let grid = div().flex().gap(px(GAP)).children((0..WEEKS).map(|w| column(year, w, picked, notes, p)));
    div()
        .id("reading-year")
        .mx(px(12.))
        .mb(px(12.))
        .p(px(16.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .rounded(px(16.))
        .border_1()
        .border_color(p.border)
        .bg(gradient::panel(p, 160.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(glyph(AppIcon::Calendar, 15., p.ember))
                .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child("Your year"))
                .child(div().flex_1())
                .child(div().id("reading-year-summary").text_xs().text_color(p.muted).child(said.join(" · ")))
                .child(crate::ui::pill::pill("reading-year-image", "Save as image…", AppIcon::Download, false, p).on_click(|_, window, cx| super::year_image::save(window, cx))),
        )
        .child(div().id("reading-year-grid").flex().gap(px(6.)).overflow_x_scroll().child(weekdays).child(grid))
        .child(legend(p))
        .into_any_element()
}

/// One week: its month's name if it starts one, then its seven days.
fn column(year: &Year, week: usize, picked: Option<Date>, notes: &BTreeMap<Date, String>, p: &Palette) -> AnyElement {
    let first = year.date(week, 0);
    let before = week.checked_sub(1).and_then(|w| year.date(w, 0));
    let month = first.filter(|d| before.is_none_or(|b| b.month() != d.month())).map(|d| d.strftime("%b").to_string()).unwrap_or_default();
    let days = year.weeks[week].iter().enumerate().map(|(day, n)| square(year, week, day, *n, (picked, notes), p));
    div().flex().flex_col().gap(px(GAP)).child(div().h(px(13.)).w(px(SQUARE)).whitespace_nowrap().text_xs().text_color(p.subtle).child(month)).children(days).into_any_element()
}

fn square(year: &Year, week: usize, day: usize, n: Option<u32>, (picked, notes): (Option<Date>, &BTreeMap<Date, String>), p: &Palette) -> AnyElement {
    let Some(n) = n else { return div().size(px(SQUARE)).into_any_element() };
    let when = year.date(week, day).map(|d| d.strftime("%a %b %-d, %Y").to_string()).unwrap_or_default();
    let date = year.date(week, day);
    let note = date.and_then(|d| notes.get(&d));
    let mut tip = match n {
        0 => format!("{when}: nothing read"),
        n => format!("{when}: {n} {} · click to list them", noun(n as usize, "story", "stories")),
    };
    if let Some(note) = note {
        tip.push_str(&format!("\nYour note: {note}"));
    }
    let noted = note.is_some();
    let frozen = date.is_some_and(|d| year.frozen.contains(&d));
    if frozen {
        tip.push_str("\nDay off: the streak freeze kept your run going");
    }
    let picked = date.is_some() && date == picked;
    div()
        .id(SharedString::from(format!("year-{week}-{day}")))
        .size(px(SQUARE))
        .rounded(px(3.))
        .bg(shade(reading_year::level(n), p))
        .when(frozen, |el| el.border_1().border_color(p.lagoon))
        .when(noted && !picked, |el| el.border_1().border_color(p.violet))
        .when(picked, |el| el.border_1().border_color(p.text))
        .when(n > 0 || noted, |el| el.cursor_pointer().hover(|el| el.border_1().border_color(p.ember)))
        .on_click(move |_, window, cx| super::day::pick(date, window, cx))
        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
        .into_any_element()
}

pub(super) fn shade(level: u8, p: &Palette) -> gpui_kit::Hsla {
    match level {
        0 => p.hairline,
        n => gradient::with_alpha(p.ember, [0.3, 0.5, 0.75, 1.][n as usize - 1]),
    }
}

fn label(text: &str, p: &Palette) -> AnyElement {
    div().h(px(SQUARE)).text_size(px(9.)).line_height(px(SQUARE)).text_color(p.subtle).child(text.to_string()).into_any_element()
}

/// "Less ▢▢▢▢▢ More", and what counts.
fn legend(p: &Palette) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .child(div().flex_1().text_xs().text_color(p.subtle).child("Each story counts once, on the day you last opened it"))
        .child(div().text_xs().text_color(p.subtle).mr(px(2.)).child("Less"))
        .children((0..=4).map(|l| div().size(px(SQUARE)).rounded(px(3.)).bg(shade(l, p))))
        .child(div().text_xs().text_color(p.subtle).ml(px(2.)).child("More"))
        .into_any_element()
}

//! One day of History: clicking a square of "Your year" lists only the
//! stories you last opened that day, with a bar above them to name it and
//! show every day again. Clicking the same square again does that too.
//! The bar also holds your note on the day (see `state::day_notes`).

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Global, Window, div, px};
use jiff::Timestamp;
use jiff::civil::Date;

use crate::state::day_notes;
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::util::format::noun;

/// The day History is showing, if only one.
#[derive(Default)]
struct Picked(Option<Date>);

impl Global for Picked {}

/// The day picked on the calendar, if any.
pub(super) fn picked(cx: &App) -> Option<Date> {
    cx.try_global::<Picked>().and_then(|p| p.0)
}

/// Show only `day`, or every day again when it's already the one shown.
pub(super) fn pick(day: Option<Date>, window: &mut Window, cx: &mut App) {
    let day = day.filter(|d| picked(cx) != Some(*d));
    cx.set_global(Picked(day));
    window.refresh();
}

/// Whether a visit at `at` (seconds) fell on `day` here.
pub(super) fn on(at: i64, day: Date) -> bool {
    Timestamp::from_second(at).is_ok_and(|t| t.to_zoned_datetime(jiff::tz::TimeZone::system()).date() == day)
}

/// "Wednesday, December 9, 2026 · 4 stories" and a way back to every day.
pub(super) fn bar(day: Date, count: usize, note: Option<String>, p: &Palette) -> AnyElement {
    let said = match count {
        0 => "nothing you opened then is still in History".to_string(),
        n => format!("{n} {}", noun(n, "story", "stories")),
    };
    let label = if note.is_some() { "Edit note" } else { "Add a note" };
    let write = crate::ui::pill::pill("history-day-note", label, AppIcon::Tag, false, p).on_click(move |_, window, cx| day_notes::edit(day, window, cx));
    let note = note.map(|text| {
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .pl(px(24.))
            .text_sm()
            .text_color(p.text)
            .child(glyph(AppIcon::Tag, 12., p.violet))
            .child(div().flex_1().min_w_0().child(text))
            .child(crate::ui::pill::pill("history-day-unnote", "Remove", AppIcon::WinClose, false, p).on_click(move |_, _, cx| day_notes::set(day, "", cx)))
    });
    let top = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(glyph(AppIcon::Calendar, 14., p.ember))
        .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(day.strftime("%A, %B %-d, %Y").to_string()))
        .child(div().flex_1().text_xs().text_color(p.muted).child(said))
        .child(write)
        .child(crate::ui::pill::pill("history-day-all", "Every day", AppIcon::WinClose, false, p).on_click(|_, window, cx| pick(None, window, cx)));
    div()
        .id("history-day")
        .mx(px(12.))
        .mb(px(8.))
        .px(px(14.))
        .py(px(10.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .rounded(px(12.))
        .bg(gradient::accent_soft(p, 90., 0.16))
        .child(top)
        .children(note)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_visit_is_on_its_own_day() {
        let at = jiff::civil::date(2026, 3, 4).at(12, 0, 0, 0).to_zoned_datetime(jiff::tz::TimeZone::system()).unwrap().timestamp().as_second();
        assert!(super::on(at, jiff::civil::date(2026, 3, 4)));
        assert!(!super::on(at, jiff::civil::date(2026, 3, 5)));
    }
}

//! The Quiet hours card under Account: hold system notifications between
//! two hours of the day (this computer's clock), and when.

use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div};

use super::controls::{card, heading, row, switch};
use crate::state::prefs;
use crate::theme::Palette;

/// The span offered when quiet hours are first turned on.
const NIGHT: (u8, u8) = (22, 7);

/// `22` as `22:00`.
pub fn hour(h: u8) -> String {
    format!("{h:02}:00")
}

/// A menu of the 24 hours; `end` picks which end of the span it sets.
fn picker(id: &'static str, span: (u8, u8), end: bool) -> impl IntoElement {
    let now = if end { span.1 } else { span.0 };
    Button::new(id).label(hour(now)).outline().small().dropdown_menu(move |menu, _, cx| {
        let span = prefs::get(cx).quiet_hours.unwrap_or(NIGHT);
        (0..24u8).fold(menu, |menu, h| {
            let chosen = if end { span.1 } else { span.0 };
            menu.item(PopupMenuItem::new(hour(h)).checked(h == chosen).on_click(move |_, _, cx| {
                prefs::update(cx, |p| {
                    let (start, stop) = p.quiet_hours.unwrap_or(NIGHT);
                    p.quiet_hours = Some(if end { (start, h) } else { (h, stop) });
                })
            }))
        })
    })
}

pub(super) fn section(p: &Palette, cx: &App) -> AnyElement {
    let span = prefs::get(cx).quiet_hours;
    let on = span.is_some();
    let span = span.unwrap_or(NIGHT);
    let mut rows = vec![
        row(
            "Quiet hours",
            "Hold system notifications for replies, people you follow, watched stories, Rising and highlights. They arrive when the quiet ends; badges in the app keep counting.",
            switch("quiet-hours", on, p, move |cx| prefs::update(cx, |p| p.quiet_hours = if on { None } else { Some(NIGHT) })),
            p,
        )
        .into_any_element(),
    ];
    if on {
        rows.push(row("From", "When the quiet starts, on this computer's clock.", picker("quiet-from", span, false), p).into_any_element());
        rows.push(row("Until", "When notifications come back. Spans past midnight work.", picker("quiet-until", span, true), p).into_any_element());
    }
    div().child(heading("Quiet hours", p)).child(card(rows, p)).into_any_element()
}

#[cfg(test)]
mod tests {
    #[test]
    fn hours_read_as_clock_times() {
        assert_eq!((super::hour(7), super::hour(22)), ("07:00".to_string(), "22:00".to_string()));
    }
}

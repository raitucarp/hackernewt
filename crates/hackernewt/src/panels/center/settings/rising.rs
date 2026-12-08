//! The Rising card under Data & sync: whether a story climbing fast
//! becomes a system notification, and how fast counts.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div};

use super::controls::{card, heading, row, segmented, switch};
use crate::state::{AppState, Route, prefs, rising};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

const LABELS: [&str; 4] = ["+25", "+50", "+100", "+200"];

pub(super) fn section(p: &Palette, cx: &App) -> AnyElement {
    let (on, gain) = (prefs::get(cx).notify_rising, prefs::get(cx).rising_gain);
    let options: Vec<(i64, &'static str)> = rising::GAINS.into_iter().zip(LABELS).collect();
    let rows = [
        row(
            "Notify me when a story climbs fast",
            "A system notification while HackerNewt is in the background. Clicking it opens the story.",
            switch("notify-rising", on, p, move |cx| prefs::update(cx, |p| p.notify_rising = !on)),
            p,
        )
        .into_any_element(),
        row(
            "Climbing fast means",
            format!("At least {gain} points gained in the last hour, counted as on the Rising page. The Rising row counts them too."),
            segmented("rising-gain", &options, &gain, p, |gain, cx| prefs::update(cx, |p| p.rising_gain = gain)),
            p,
        )
        .into_any_element(),
        row(
            "Rising",
            "The stories climbing fastest right now.",
            pill("settings-open-rising", "Open Rising", AppIcon::Trend, false, p).on_click(|_, _, cx| AppState::go(Route::Rising, cx)),
            p,
        )
        .into_any_element(),
    ];
    div().child(heading("Rising", p)).child(card(rows, p)).into_any_element()
}

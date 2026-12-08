//! The Watching card under Account: how many stories you watch, and
//! whether their new comments become system notifications.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div};

use super::controls::{card, heading, row, switch};
use crate::state::{AppState, Route, prefs, watching};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

pub(super) fn section(p: &Palette, cx: &App) -> AnyElement {
    let notify = prefs::get(cx).notify_watching;
    let watched = match watching::list(cx).stories.len() {
        0 => "You aren't watching any stories yet".to_string(),
        1 => "Watching 1 story".to_string(),
        n => format!("Watching {n} stories"),
    };
    let rows = [
        row(
            watched,
            "Each one is checked every 2 minutes, and when Hacker News reports a change.",
            pill("settings-open-watching", "Open Watching", AppIcon::Eye, false, p).on_click(|_, _, cx| AppState::go(Route::Watching, cx)),
            p,
        )
        .into_any_element(),
        row(
            "Notify me about new comments on stories I watch",
            "A system notification while HackerNewt is in the background. Clicking it opens the story.",
            switch("notify-watching", notify, p, move |cx| prefs::update(cx, |p| p.notify_watching = !notify)),
            p,
        )
        .into_any_element(),
    ];
    div().child(heading("Watching", p)).child(card(rows, p)).into_any_element()
}

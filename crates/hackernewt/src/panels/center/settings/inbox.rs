//! The Inbox card under Account: whose replies are watched, and whether new
//! ones become system notifications.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div};

use super::controls::{card, heading, row, switch};
use crate::state::{AppState, Route, inbox, prefs};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

pub(super) fn section(p: &Palette, cx: &App) -> AnyElement {
    let notify = prefs::get(cx).notify_replies;
    let watching = match inbox::name(cx) {
        Some(name) => (format!("Watching @{name}"), "Direct replies to the 30 newest posts, checked every few minutes."),
        None => ("Nobody watched yet".to_string(), "Sign in above, or pick a username on the Inbox page."),
    };
    let rows = [
        row(watching.0, watching.1, pill("settings-open-inbox", "Open Inbox", AppIcon::Inbox, false, p).on_click(|_, _, cx| AppState::go(Route::Inbox, cx)), p).into_any_element(),
        row(
            "Notify me about new replies",
            "A system notification when someone replies while HackerNewt is in the background. Clicking it opens the reply.",
            switch("notify-replies", notify, p, move |cx| prefs::update(cx, |p| p.notify_replies = !notify)),
            p,
        )
        .into_any_element(),
    ];
    div().child(heading("Inbox", p)).child(card(rows, p)).into_any_element()
}

//! The Following card under Account: how many people you follow, and
//! whether their new posts become system notifications.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div};

use super::controls::{card, heading, row, switch};
use crate::state::{AppState, Route, follows, prefs};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

pub(super) fn section(p: &Palette, cx: &App) -> AnyElement {
    let notify = prefs::get(cx).notify_follows;
    let count = follows::list(cx).people.len();
    let following = match count {
        0 => "You don't follow anyone yet".to_string(),
        1 => "Following 1 person".to_string(),
        n => format!("Following {n} people"),
    };
    let rows = [
        row(
            following,
            "Their profiles are checked when Hacker News reports a change, and every five minutes.",
            pill("settings-open-following", "Open Following", AppIcon::UserCheck, false, p).on_click(|_, _, cx| AppState::go(Route::Following, cx)),
            p,
        )
        .into_any_element(),
        row(
            "Notify me when people I follow post",
            "A system notification while HackerNewt is in the background. Clicking it opens the post.",
            switch("notify-follows", notify, p, move |cx| prefs::update(cx, |p| p.notify_follows = !notify)),
            p,
        )
        .into_any_element(),
    ];
    div().child(heading("Following", p)).child(card(rows, p)).into_any_element()
}

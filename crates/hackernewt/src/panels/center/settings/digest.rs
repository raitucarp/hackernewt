//! The Daily digest card under Account: a notification once a day, at an
//! hour you choose, with the day's top stories you haven't opened; and
//! the switches of the weekly report (see `state::weekly`) and the Monday
//! Revisit digest (see `state::revisit_digest`).

use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div};

use super::controls::{card, heading, row, switch};
use super::quiet::hour;
use crate::state::{AppState, Route, prefs, revisit_digest};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

/// The hour offered when the digest is first turned on.
const MORNING: u8 = 8;

fn picker(now: u8) -> impl IntoElement {
    Button::new("digest-hour").label(hour(now)).outline().small().dropdown_menu(move |menu, _, cx| {
        let chosen = prefs::get(cx).digest_hour.unwrap_or(MORNING);
        (0..24u8).fold(menu, |menu, h| menu.item(PopupMenuItem::new(hour(h)).checked(h == chosen).on_click(move |_, _, cx| prefs::update(cx, |p| p.digest_hour = Some(h)))))
    })
}

pub(super) fn section(p: &Palette, cx: &App) -> AnyElement {
    let at = prefs::get(cx).digest_hour;
    let on = at.is_some();
    let mut rows = vec![
        row(
            "Daily digest",
            "Once a day, a notification with how many of the day's top stories (front page and Best) you haven't opened. Clicking it opens the Daily digest page.",
            switch("digest-on", on, p, move |cx| prefs::update(cx, |p| p.digest_hour = if on { None } else { Some(MORNING) })),
            p,
        )
        .into_any_element(),
    ];
    if let Some(at) = at {
        rows.push(row("At", "On this computer's clock. If HackerNewt starts later in the day, the digest comes then.", picker(at), p).into_any_element());
    }
    let open = pill("settings-open-digest", "Open Daily digest", AppIcon::News, false, p).on_click(|_, _, cx| AppState::go(Route::Digest, cx));
    rows.push(row("The page", "Today's digest, any time.", open, p).into_any_element());
    let weekly = prefs::get(cx).weekly_report;
    rows.push(
        row(
            "Weekly report",
            "On Sunday evenings, a notification summing up your week: stories read against the week before, and the site you read most. Clicking it shows Your week on History.",
            switch("weekly-on", weekly, p, move |cx| prefs::update(cx, |p| p.weekly_report = !weekly)),
            p,
        )
        .into_any_element(),
    );
    let revisit = revisit_digest::on(cx);
    rows.push(
        row(
            "Revisit digest",
            "On Monday mornings, a notification with three passages from your highlights, a week old or more. Clicking it opens Highlights.",
            switch("revisit-digest-on", revisit, p, move |cx| revisit_digest::set_on(!revisit, cx)),
            p,
        )
        .into_any_element(),
    );
    div().child(heading("Daily digest", p)).child(card(rows, p)).into_any_element()
}

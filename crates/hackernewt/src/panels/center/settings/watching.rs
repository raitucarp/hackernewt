//! The Watching card under Account: how many stories you watch, and
//! whether their new comments become system notifications; and whether
//! Read later stories due today do, the evening streak nudge, saved
//! searches' new posts, and at
//! which hour Catch up is offered.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div};

use super::controls::{card, heading, row, segmented, switch};
use crate::state::{AppState, Route, catch_up_alert, flags, prefs, read_by_alert, search_alerts, search_digest, streak_nudge, watching};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

/// Off, or one of the hours offered.
const CHOICES: [(Option<u8>, &str); 5] = [(None, "Off"), (Some(7), "7:00"), (Some(8), "8:00"), (Some(9), "9:00"), (Some(10), "10:00")];

pub(super) fn section(p: &Palette, cx: &App) -> AnyElement {
    let (notify, followups, due, searches) = (prefs::get(cx).notify_watching, prefs::get(cx).notify_followups, read_by_alert::on(cx), search_alerts::on(cx));
    let (streak, freeze) = (streak_nudge::on(cx), flags::get(flags::STREAK_FREEZE, false, cx));
    let digest = search_digest::on(cx);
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
        row(
            "Catch up in the morning",
            "At this hour, once a day, a system notification says how many watched threads have new comments. Clicking it starts Catch up. Nothing comes on a day with nothing new.",
            segmented("catch-up-at", &CHOICES, &catch_up_alert::at(cx), p, catch_up_alert::set_at),
            p,
        )
        .into_any_element(),
        row(
            "Notify me when a poster answers in a thread I read",
            "Stories you read in the last 3 days are checked every 20 minutes for new comments by the person who posted them. History marks them too.",
            switch("notify-followups", followups, p, move |cx| prefs::update(cx, |p| p.notify_followups = !followups)),
            p,
        )
        .into_any_element(),
        row(
            "Remind me when Read later stories are due",
            "Once a day, a system notification counts the unread stories whose read-by date is today or past. Clicking it opens Read later.",
            switch("notify-read-by", due, p, move |cx| read_by_alert::set_on(!due, cx)),
            p,
        )
        .into_any_element(),
        row(
            "Nudge me in the evening to keep my reading streak",
            "From 19:00, on a day you haven't opened a story yet after reading two or more days in a row, one system notification says how long the run is. Clicking it opens History.",
            switch("notify-streak", streak, p, move |cx| streak_nudge::set_on(!streak, cx)),
            p,
        )
        .into_any_element(),
        row(
            "Let one day off a week keep my streak",
            "The streak freeze: a single day without a story, Monday to Sunday, doesn't end the run on History. A second one that week does. Days it saves get a blue ring.",
            switch("streak-freeze", freeze, p, move |cx| flags::set(flags::STREAK_FREEZE, !freeze, cx)),
            p,
        )
        .into_any_element(),
        row(
            "Notify me about new posts for saved searches",
            "Each pinned search is asked every 10 minutes; when it finds more, a system notification says how many. Clicking it runs the search.",
            switch("notify-saved-search", searches, p, move |cx| search_alerts::set_on(!searches, cx)),
            p,
        )
        .into_any_element(),
        row(
            "Bundle saved searches into one morning notification",
            "Instead of a notification per search as posts come, what they find adds up and arrives once, at 8:00, naming each search and its count. Clicking it runs the busiest one.",
            switch("search-digest", digest, p, move |cx| flags::set(flags::SEARCH_DIGEST, !digest, cx)),
            p,
        )
        .into_any_element(),
    ];
    div().child(heading("Watching", p)).child(card(rows, p)).into_any_element()
}

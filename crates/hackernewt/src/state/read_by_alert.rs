//! Read-by reminders: once a day, the first time HackerNewt finds unread
//! stories in Read later due today or overdue (see `read_by`), a system
//! notification says how many; clicking it opens Read later. Quiet hours
//! hold it like any other. A switch under Account turns it off; both the
//! switch and the day last told are kept in the cache's settings.

use std::time::Duration;

use gpui_kit::{App, Global, SystemNotification};

use super::{AppState, Route, read_by, read_later};
use crate::util::format::noun;

const ON: &str = "read_by_notify";
const TOLD: &str = "read_by_told";
const TAG: &str = "read-by";
/// How often the dates are looked at.
const EVERY: Duration = Duration::from_secs(30 * 60);

struct Alert {
    on: bool,
    /// The day (`YYYY-MM-DD`) the last notification went out.
    told: String,
}

impl Global for Alert {}

pub fn init(cx: &mut App) {
    let store = AppState::hub(cx).store();
    let (on, told) = (store.setting(ON).unwrap_or(true), store.setting(TOLD).unwrap_or_default());
    cx.set_global(Alert { on, told });
    cx.spawn(async move |cx| {
        // After the in-app note, which comes a few seconds in.
        cx.background_executor().timer(Duration::from_secs(12)).await;
        loop {
            cx.update(tick);
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

/// Whether read-by reminders become system notifications.
pub fn on(cx: &App) -> bool {
    cx.try_global::<Alert>().is_none_or(|a| a.on)
}

pub fn set_on(on: bool, cx: &mut App) {
    cx.global_mut::<Alert>().on = on;
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(ON, &on)
    {
        log::warn!("could not save the read-by reminder switch: {err}");
    }
    cx.refresh_windows();
}

/// Where clicking a notification with `tag` goes, if it is a read-by reminder.
pub fn route(tag: &str) -> Option<Route> {
    (tag == TAG).then(|| Route::Saved(Some(read_later::ID.into())))
}

/// Tell about today's due stories, if not told today.
fn tick(cx: &mut App) {
    let today = crate::util::time::day(hn_cache::now());
    if crate::demo::get(cx).is_some() || !on(cx) || cx.global::<Alert>().told == today {
        return;
    }
    let due = read_by::due_today(cx);
    if due == 0 {
        return;
    }
    cx.global_mut::<Alert>().told = today.clone();
    if let Err(err) = AppState::hub(cx).store().set_setting(TOLD, &today) {
        log::warn!("could not save the read-by reminder day: {err}");
    }
    let body = format!("{due} {} in Read later due today. Click to open the queue.", noun(due, "story", "stories"));
    let note = SystemNotification { tag: TAG.into(), title: "Read by today".into(), body: body.into(), actions: Vec::new() };
    crate::state::quiet::show(note, ("read-by reminder", "read-by reminders"), cx);
}

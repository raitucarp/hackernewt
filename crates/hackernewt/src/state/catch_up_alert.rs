//! Catch up on a schedule: at an hour you choose (off at first), once a
//! day, a system notification says how many watched threads have new
//! comments; clicking it starts Catch up on the first (see `catch_up`).
//! Nothing is sent on a day with nothing new. Quiet hours hold it like any
//! other. The hour and the day last told are kept in the cache's settings.

use std::time::Duration;

use gpui_kit::{App, Global, SystemNotification};

use super::{AppState, Route, catch_up};
use crate::util::format::noun;

const AT: &str = "catch_up_at";
const TOLD: &str = "catch_up_told";
const TAG: &str = "catch-up";
const EVERY: Duration = Duration::from_secs(10 * 60);

struct Schedule {
    at: Option<u8>,
    told: String,
}

impl Global for Schedule {}

pub fn init(cx: &mut App) {
    let store = AppState::hub(cx).store();
    let (at, told) = (store.setting(AT).unwrap_or(None), store.setting(TOLD).unwrap_or_default());
    cx.set_global(Schedule { at, told });
    cx.spawn(async move |cx| {
        cx.background_executor().timer(Duration::from_secs(20)).await;
        loop {
            cx.update(tick);
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

/// The hour Catch up is offered, if it is.
pub fn at(cx: &App) -> Option<u8> {
    cx.try_global::<Schedule>().and_then(|s| s.at)
}

pub fn set_at(at: Option<u8>, cx: &mut App) {
    cx.global_mut::<Schedule>().at = at;
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(AT, &at)
    {
        log::warn!("could not save the Catch up hour: {err}");
    }
    cx.refresh_windows();
}

/// Where clicking the notification goes: the first thread of a new Catch
/// up, or Watching when everything was read meanwhile.
pub fn route(tag: &str, cx: &mut App) -> Option<Route> {
    (tag == TAG).then(|| catch_up::begin(cx).unwrap_or(Route::Watching))
}

/// Demo mode: `"catch_up_at": 8`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    if let Some(at) = app.get("catch_up_at").and_then(|v| v.as_u64()) {
        cx.set_global(Schedule { at: u8::try_from(at).ok(), told: String::new() });
    }
}

/// Whether it's time: past the hour on a day not told yet.
pub fn due(at: Option<u8>, hour: u8, today: &str, told: &str) -> bool {
    at.is_some_and(|at| hour >= at) && today != told
}

fn tick(cx: &mut App) {
    let today = crate::util::time::day(hn_cache::now());
    let hour = jiff::ZonedDateTime::now().hour() as u8;
    let state = cx.global::<Schedule>();
    if crate::demo::get(cx).is_some() || !due(state.at, hour, &today, &state.told) {
        return;
    }
    let waiting = catch_up::waiting(cx);
    if waiting == 0 {
        return;
    }
    cx.global_mut::<Schedule>().told = today.clone();
    if let Err(err) = AppState::hub(cx).store().set_setting(TOLD, &today) {
        log::warn!("could not save the Catch up day: {err}");
    }
    let body = format!("{waiting} watched {} new comments. Click to catch up.", noun(waiting, "thread has", "threads have"));
    let note = SystemNotification { tag: TAG.into(), title: "Catch up".into(), body: body.into(), actions: Vec::new() };
    crate::state::quiet::show(note, ("Catch up", "Catch up"), cx);
}

#[cfg(test)]
mod tests {
    #[test]
    fn tells_once_a_day_after_the_hour() {
        assert!(super::due(Some(8), 9, "2026-12-12", "2026-12-11"));
        assert!(!super::due(Some(8), 7, "2026-12-12", "2026-12-11"));
        assert!(!super::due(Some(8), 9, "2026-12-12", "2026-12-12"));
        assert!(!super::due(None, 9, "2026-12-12", ""));
    }
}

//! The streak nudge: in the evening (from 19:00), when you have read on
//! at least two days in a row up to yesterday and opened nothing yet
//! today, one system notification says how long the run is, so it needn't
//! end. Clicking it opens History. Once a day at most, held by quiet
//! hours like any other; a switch under Account turns it off. Both the
//! switch and the day last told are kept in the cache's settings.

use std::time::Duration;

use gpui_kit::{App, Global, SystemNotification};

use super::{AppState, Route, reading, reading_year};

const ON: &str = "streak_nudge";
const TOLD: &str = "streak_nudge_told";
const TAG: &str = "streak-nudge";
/// The hour, here, from which the nudge may come.
const FROM: i8 = 19;
const EVERY: Duration = Duration::from_secs(20 * 60);

struct Nudge {
    on: bool,
    told: String,
}

impl Global for Nudge {}

pub fn init(cx: &mut App) {
    let store = AppState::hub(cx).store();
    let (on, told) = (store.setting(ON).unwrap_or(true), store.setting(TOLD).unwrap_or_default());
    cx.set_global(Nudge { on, told });
    cx.spawn(async move |cx| {
        cx.background_executor().timer(Duration::from_secs(20)).await;
        loop {
            cx.update(tick);
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

/// Whether the evening nudge is on.
pub fn on(cx: &App) -> bool {
    cx.try_global::<Nudge>().is_none_or(|n| n.on)
}

pub fn set_on(on: bool, cx: &mut App) {
    cx.global_mut::<Nudge>().on = on;
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(ON, &on)
    {
        log::warn!("could not save the streak nudge switch: {err}");
    }
    cx.refresh_windows();
}

/// Where clicking the nudge goes.
pub fn route(tag: &str) -> Option<Route> {
    (tag == TAG).then_some(Route::History)
}

/// The run to keep, if the nudge is due: days in a row up to yesterday,
/// with nothing yet today, at or after `FROM` o'clock.
pub fn due(times: &[i64], now: i64, tz: &jiff::tz::TimeZone, freeze: bool) -> Option<u32> {
    let hour = jiff::Timestamp::from_second(now).ok()?.to_zoned_datetime(tz.clone()).hour();
    let year = reading_year::of(times, now, tz, freeze);
    let today = year.weeks.last()?.iter().rev().flatten().next().copied()?;
    (hour >= FROM && today == 0 && year.current >= 2).then_some(year.current)
}

fn tick(cx: &mut App) {
    let today = crate::util::time::day(hn_cache::now());
    if crate::demo::get(cx).is_some() || !on(cx) || cx.global::<Nudge>().told == today {
        return;
    }
    let times: Vec<i64> = reading::history(cx).into_iter().map(|(_, m)| m.at).collect();
    let freeze = super::flags::get(super::flags::STREAK_FREEZE, false, cx);
    let Some(run) = due(&times, hn_cache::now(), &jiff::tz::TimeZone::system(), freeze) else { return };
    cx.global_mut::<Nudge>().told = today.clone();
    if let Err(err) = AppState::hub(cx).store().set_setting(TOLD, &today) {
        log::warn!("could not save the streak nudge day: {err}");
    }
    let body = format!("You've read on {run} days in a row. Open a story today to keep it going.");
    let note = SystemNotification { tag: TAG.into(), title: format!("Keep your {run}-day streak").into(), body: body.into(), actions: Vec::new() };
    crate::state::quiet::show(note, ("streak nudge", "streak nudges"), cx);
}

#[cfg(test)]
mod tests {
    use jiff::tz::TimeZone;

    fn at(day: i8, hour: i8) -> i64 {
        jiff::civil::date(2026, 3, day).at(hour, 0, 0, 0).to_zoned_datetime(TimeZone::UTC).unwrap().timestamp().as_second()
    }

    #[test]
    fn only_in_the_evening_with_a_run_and_nothing_today() {
        let read = [at(2, 9), at(3, 9), at(4, 9)];
        assert_eq!(super::due(&read, at(5, 20), &TimeZone::UTC, false), Some(3));
        assert_eq!(super::due(&read, at(5, 10), &TimeZone::UTC, false), None);
        assert_eq!(super::due(&[at(4, 9)], at(5, 20), &TimeZone::UTC, false), None);
        assert_eq!(super::due(&[at(3, 9), at(4, 9), at(5, 8)], at(5, 20), &TimeZone::UTC, false), None);
    }
}

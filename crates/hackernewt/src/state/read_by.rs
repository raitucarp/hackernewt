//! Read by a date: a deadline on a story in Read later (today, tomorrow,
//! Friday or in a week), the end of that day on this computer's clock.
//! Its card on the Saved page says so, in orange once it's due; a few
//! seconds after HackerNewt starts, a note says how many unread ones are
//! due or overdue. Kept in the cache's settings.

use std::collections::BTreeMap;
use std::time::Duration;

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Global};
use hn_api::ItemId;
use jiff::civil::{Date, Weekday};
use jiff::{ToSpan as _, ZonedDateTime};

use super::{AppState, read_later, reading};
use crate::util::format::noun;

const KEY: &str = "read_by";

#[derive(Default)]
struct ReadBy(BTreeMap<ItemId, i64>);

impl Global for ReadBy {}

pub fn init(cx: &mut App) {
    let list: BTreeMap<ItemId, i64> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(ReadBy(list));
    cx.spawn(async move |cx| {
        cx.background_executor().timer(Duration::from_secs(8)).await;
        cx.update(nudge);
    })
    .detach();
}

/// The second `id` is due by, if it has a date.
pub fn get(id: ItemId, cx: &App) -> Option<i64> {
    cx.try_global::<ReadBy>()?.0.get(&id).copied()
}

/// Give `id` a date (the second it ends), or take it away.
pub fn set(id: ItemId, by: Option<i64>, cx: &mut App) {
    let list = &mut cx.default_global::<ReadBy>().0;
    match by {
        Some(by) => list.insert(id, by),
        None => list.remove(&id),
    };
    let list = list.clone();
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(KEY, &list)
    {
        log::warn!("could not save read-by dates: {err}");
    }
    cx.refresh_windows();
}

/// Demo mode: `"read_by": {"<id>": days from today}`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(days) = app.get("read_by").and_then(|v| v.as_object()) else { return };
    let now = ZonedDateTime::now();
    let list = days.iter().filter_map(|(id, days)| Some((id.parse().ok()?, end_of(now.date().checked_add(days.as_i64()?.days()).ok()?, &now)?))).collect();
    cx.set_global(ReadBy(list));
}

/// The last second of `day`, where `now` is.
fn end_of(day: Date, now: &ZonedDateTime) -> Option<i64> {
    day.at(23, 59, 59, 0).to_zoned_datetime(now.time_zone().clone()).ok().map(|z| z.timestamp().as_second())
}

/// The dates offered, seen from `now`: Friday only before Friday.
pub fn choices(now: &ZonedDateTime) -> Vec<(&'static str, i64)> {
    let today = now.date();
    let day = i64::from(today.weekday().to_monday_one_offset());
    let mut out = vec![("Today", 0), ("Tomorrow", 1)];
    if day < 4 {
        out.push(("This Friday", 5 - day));
    }
    out.push(("In a week", 7));
    out.into_iter().filter_map(|(label, days)| Some((label, end_of(today.checked_add(days.days()).ok()?, now)?))).collect()
}

/// "Read by Friday", "Overdue since yesterday"…, and whether it's due.
pub fn label(by: i64, now: &ZonedDateTime) -> (String, bool) {
    let Ok(at) = jiff::Timestamp::from_second(by).map(|t| t.to_zoned_datetime(now.time_zone().clone())) else { return (String::new(), false) };
    let days = (at.date() - now.date()).get_days();
    let weekday = |w: Weekday| format!("{w:?}");
    let said = match days {
        0 => "Read by today".to_string(),
        1 => "Read by tomorrow".to_string(),
        2..=6 => format!("Read by {}", weekday(at.date().weekday())),
        -1 => "Overdue since yesterday".to_string(),
        d if d < -1 && d > -7 => format!("Overdue since {}", weekday(at.date().weekday())),
        d if d < 0 => format!("Overdue since {}", at.date().strftime("%b %-d")),
        _ => format!("Read by {}", at.date().strftime("%b %-d")),
    };
    (said, days <= 0)
}

/// How many queued, unread stories are due by the end of today.
pub fn due_today(cx: &App) -> usize {
    let end = end_of(ZonedDateTime::now().date(), &ZonedDateTime::now()).unwrap_or_default();
    cx.try_global::<ReadBy>().map_or(0, |r| r.0.iter().filter(|(id, by)| **by <= end && read_later::queued(**id, cx) && reading::mark(**id, cx).is_none()).count())
}

/// Say how many queued, unread stories are due today or overdue.
fn nudge(cx: &mut App) {
    // The demo is known only once it has started: keep its pictures quiet.
    if crate::demo::get(cx).is_some() {
        return;
    }
    let due = due_today(cx);
    let Some(window) = cx.active_window().or_else(|| cx.windows().first().copied()).filter(|_| due > 0) else { return };
    let said = format!("{due} {} in Read later due today", noun(due, "story", "stories"));
    let _ = window.update(cx, |_, window, cx| window.push_notification(said, cx));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_when_and_whether_due() {
        let now: ZonedDateTime = "2026-12-09T14:00[UTC]".parse().unwrap();
        let on = |date: &str| end_of(date.parse().unwrap(), &now).unwrap();
        assert_eq!(label(on("2026-12-09"), &now), ("Read by today".into(), true));
        assert_eq!(label(on("2026-12-11"), &now), ("Read by Friday".into(), false));
        assert_eq!(label(on("2026-12-08"), &now), ("Overdue since yesterday".into(), true));
        assert_eq!(label(on("2026-12-20"), &now), ("Read by Dec 20".into(), false));
        let offered: Vec<&str> = choices(&now).into_iter().map(|(l, _)| l).collect();
        assert_eq!(offered, ["Today", "Tomorrow", "This Friday", "In a week"]);
    }
}

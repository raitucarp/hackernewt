//! Reminders: "Remind me" on a thread picks a time (in an hour, this
//! evening, tomorrow morning, ...), and at that time a system notification
//! brings the thread back; clicking it opens the thread. Reminders are kept
//! in the store, so they survive a restart; one missed while HackerNewt was
//! closed arrives when it next starts.

use std::collections::BTreeMap;
use std::time::Duration;

use gpui_kit::{App, Global, SystemNotification};
use hn_api::{Item, ItemId};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};

use super::{AppState, Route};

const KEY: &str = "reminders";
const TAG: &str = "remind-";
const EVERY: Duration = Duration::from_secs(20);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reminder {
    /// Unix seconds.
    pub at: i64,
    pub title: String,
}

#[derive(Default)]
struct Reminders(BTreeMap<ItemId, Reminder>);

impl Global for Reminders {}

pub fn get(id: ItemId, cx: &App) -> Option<Reminder> {
    cx.try_global::<Reminders>()?.0.get(&id).cloned()
}

/// The times offered, as (label, unix seconds), seen from `now` in `tz`.
pub fn choices(now: i64, tz: &TimeZone) -> Vec<(String, i64)> {
    let Ok(zoned) = Timestamp::from_second(now).map(|t| t.to_zoned_datetime(tz.clone())) else { return Vec::new() };
    let at =
        |days: i64, hour: i8| zoned.date().checked_add(jiff::Span::new().days(days)).ok()?.at(hour, 0, 0, 0).to_zoned_datetime(tz.clone()).ok().map(|z| z.timestamp().as_second());
    let mut out = vec![("In 1 hour".to_string(), now + 3600), ("In 3 hours".to_string(), now + 3 * 3600)];
    if zoned.hour() < 18
        && let Some(evening) = at(0, 19)
    {
        out.push(("This evening, 19:00".to_string(), evening));
    }
    out.extend(at(1, 9).map(|t| ("Tomorrow morning, 09:00".to_string(), t)));
    out.extend(at(7, 9).map(|t| ("In a week, 09:00".to_string(), t)));
    out
}

/// Remind about `item` at `at`; says when.
pub fn set(item: &Item, at: i64, cx: &mut App) -> String {
    let reminder = Reminder { at, title: item.title().to_string() };
    cx.default_global::<Reminders>().0.insert(item.id, reminder);
    save(cx);
    format!("I'll remind you {}", when(at))
}

pub fn cancel(id: ItemId, cx: &mut App) {
    cx.default_global::<Reminders>().0.remove(&id);
    save(cx);
}

/// "today at 19:00", "tomorrow at 09:00", "on Monday at 09:00".
pub fn when(at: i64) -> String {
    let Ok(zoned) = Timestamp::from_second(at).map(|t| t.to_zoned_datetime(TimeZone::system())) else { return String::new() };
    let day = crate::util::time::day_heading(at, hn_cache::now());
    let day = match day.as_str() {
        "Today" | "Yesterday" => day.to_lowercase(),
        _ if crate::util::time::day_heading(at - 86_400, hn_cache::now()) == "Today" => "tomorrow".into(),
        _ => format!("on {day}"),
    };
    format!("{day} at {}", zoned.strftime("%H:%M"))
}

/// Where clicking a reminder's notification goes.
pub fn route(tag: &str) -> Option<Route> {
    tag.strip_prefix(TAG).and_then(|id| id.parse().ok()).map(Route::Item)
}

fn save(cx: &mut App) {
    cx.refresh_windows();
    if crate::demo::get(cx).is_some() {
        return;
    }
    let all = cx.global::<Reminders>().0.clone();
    if let Err(err) = AppState::hub(cx).store().set_setting(KEY, &all) {
        log::warn!("could not save reminders: {err}");
    }
}

pub fn init(cx: &mut App) {
    let kept: BTreeMap<ItemId, Reminder> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(Reminders(kept));
    if crate::demo::get(cx).is_some() {
        return;
    }
    cx.spawn(async move |cx| {
        // Not while the first window is still opening.
        cx.background_executor().timer(Duration::from_secs(10)).await;
        loop {
            cx.update(fire_due);
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

/// Announce the reminders whose time has come, and drop them.
fn fire_due(cx: &mut App) {
    let now = hn_cache::now();
    let due: Vec<(ItemId, Reminder)> = cx.global::<Reminders>().0.iter().filter(|(_, r)| r.at <= now).map(|(id, r)| (*id, r.clone())).collect();
    if due.is_empty() {
        return;
    }
    for (id, reminder) in due {
        cx.global_mut::<Reminders>().0.remove(&id);
        let note = SystemNotification { tag: format!("{TAG}{id}").into(), title: "Reminder".into(), body: reminder.title.clone().into(), actions: Vec::new() };
        crate::state::quiet::show(note, ("reminder", "reminders"), cx);
        crate::ui::toast::show(format!("Reminder: {}", reminder.title), None, cx);
    }
    save(cx);
}

/// Demo mode: `"reminders": { "<id>": hours_from_now }`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(map) = app.get("reminders").and_then(|v| v.as_object()) else { return };
    let items = AppState::items(cx).read(cx);
    let all = map.iter().filter_map(|(id, hours)| {
        let id: ItemId = id.parse().ok()?;
        let title = items.get(id).map(|i| i.title().to_string()).unwrap_or_default();
        Some((id, Reminder { at: hn_cache::now() + (hours.as_f64()? * 3600.) as i64, title }))
    });
    cx.set_global(Reminders(all.collect()));
}

#[cfg(test)]
mod tests {
    use super::*;

    // 2026-12-10 12:00 UTC.
    const NOW: i64 = 1_796_904_000;

    #[test]
    fn offers_the_evening_only_before_six() {
        let all = choices(NOW, &TimeZone::UTC);
        let labels: Vec<&str> = all.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(labels, ["In 1 hour", "In 3 hours", "This evening, 19:00", "Tomorrow morning, 09:00", "In a week, 09:00"]);
        assert_eq!(all[2].1, NOW + 7 * 3600);
        assert_eq!(all[3].1, NOW + 21 * 3600);
        assert_eq!(all[4].1, NOW + 7 * 86_400 - 3 * 3600);
        assert!(!choices(NOW + 8 * 3600, &TimeZone::UTC).iter().any(|(l, _)| l.starts_with("This evening")));
    }
}

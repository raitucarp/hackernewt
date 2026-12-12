//! Snoozed stories: a story you put off leaves the feeds, the boards,
//! Rising and Live activity for a day, three days, a week, or until this
//! evening, the weekend or Monday morning, then comes back by itself. Its
//! thread still opens from anywhere else. Kept in the cache's settings
//! until it wakes.

use std::collections::BTreeMap;
use std::time::Duration;

use gpui_kit::{App, Global};
use hn_api::{Item, ItemId};

use super::AppState;

#[path = "snooze_when.rs"]
pub mod when;

const KEY: &str = "snoozed";
const DAY: i64 = 86_400;
/// How often stories whose time is up are let go.
const EVERY: Duration = Duration::from_secs(600);

/// How long, in days, as the menu offers it.
pub const SPANS: [(i64, &str); 3] = [(1, "For a day"), (3, "For 3 days"), (7, "For a week")];

#[derive(Default)]
struct Snoozed(BTreeMap<ItemId, i64>);

impl Global for Snoozed {}

pub fn init(cx: &mut App) {
    let list: BTreeMap<ItemId, i64> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(Snoozed(list));
    if crate::demo::get(cx).is_some() {
        return;
    }
    cx.spawn(async move |cx| {
        loop {
            cx.update(wake_due);
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

/// Whether `id` is snoozed now.
pub fn sleeping(id: ItemId, cx: &App) -> bool {
    cx.try_global::<Snoozed>().and_then(|s| s.0.get(&id)).is_some_and(|until| *until > hn_cache::now())
}

/// What the message says for `days`.
pub fn phrase(days: i64) -> String {
    match days {
        1 => "until tomorrow".into(),
        7 => "for a week".into(),
        n => format!("for {n} days"),
    }
}

/// Snooze `story` for `days`; says what happened.
pub fn snooze(story: &Item, days: i64, cx: &mut App) -> String {
    until(story, hn_cache::now() + days * DAY, &phrase(days), cx)
}

/// Snooze `story` until the second `at`; `said` is how the message puts it.
pub fn until(story: &Item, at: i64, said: &str, cx: &mut App) -> String {
    cx.default_global::<Snoozed>().0.insert(story.id, at);
    save(cx);
    format!("Snoozed {said}")
}

/// Every snoozed story and when it wakes.
pub fn all(cx: &App) -> Vec<(ItemId, i64)> {
    cx.try_global::<Snoozed>().map(|s| s.0.iter().map(|(id, until)| (*id, *until)).collect()).unwrap_or_default()
}

/// Demo mode: `"snoozed": {"<id>": hours}`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(list) = app.get("snoozed").and_then(|v| v.as_object()) else { return };
    let now = hn_cache::now();
    cx.set_global(Snoozed(list.iter().filter_map(|(id, h)| Some((id.parse().ok()?, now + (h.as_f64()? * 3600.) as i64))).collect()));
}

/// Bring `id` back now.
pub fn wake(id: ItemId, cx: &mut App) {
    if cx.default_global::<Snoozed>().0.remove(&id).is_some() {
        save(cx);
    }
}

/// Forget the stories whose time is up, and show them again.
fn wake_due(cx: &mut App) {
    let now = hn_cache::now();
    let list = &mut cx.default_global::<Snoozed>().0;
    let before = list.len();
    list.retain(|_, until| *until > now);
    if list.len() != before {
        save(cx);
    }
}

fn save(cx: &mut App) {
    let list = cx.default_global::<Snoozed>().0.clone();
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(KEY, &list)
    {
        log::warn!("could not save snoozed stories: {err}");
    }
    cx.refresh_windows();
}

#[cfg(test)]
mod tests {
    use super::phrase;

    #[test]
    fn says_how_long() {
        assert_eq!([phrase(1), phrase(3), phrase(7)], ["until tomorrow", "for 3 days", "for a week"]);
    }
}

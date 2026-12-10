//! Karma history: the watched user's karma, one reading a day, so their
//! profile can draw how it grew. Read whenever the profile is fetched
//! (every few minutes while HackerNewt runs); a year is kept.

use gpui_kit::{App, AppContext as _, Global};
use serde::{Deserialize, Serialize};

use super::AppState;

const KEY: &str = "karma_history";
const DAY: i64 = 86_400;
const KEEP: usize = 366;

/// Whose karma, and each day's last reading (day start, karma).
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
struct History {
    name: String,
    days: Vec<(i64, i64)>,
}

impl Global for History {}

pub fn init(cx: &mut App) {
    let history: History = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(history);
}

/// Note `name`'s karma as the store has it, and ask for it afresh.
pub fn look(name: &str, cx: &mut App) {
    let users = AppState::users(cx);
    users.update(cx, |users, cx| {
        users.ensure_user(name, cx);
        users.refresh(&[name.to_string()], cx);
    });
    if let Some(karma) = users.read(cx).user(name).map(|u| u.karma) {
        record(name, karma, hn_cache::now(), cx);
    }
}

fn record(name: &str, karma: i64, now: i64, cx: &mut App) {
    let mut history = cx.global::<History>().clone();
    if history.name != name {
        history = History { name: name.to_string(), days: Vec::new() };
    }
    let day = now - now.rem_euclid(DAY);
    match history.days.last_mut() {
        Some(last) if last.0 == day => last.1 = karma,
        _ => history.days.push((day, karma)),
    }
    let extra = history.days.len().saturating_sub(KEEP);
    history.days.drain(..extra);
    if &history == cx.global::<History>() {
        return;
    }
    cx.set_global(history.clone());
    let store = AppState::hub(cx).store().clone();
    cx.background_spawn(async move {
        if let Err(err) = store.set_setting(KEY, &history) {
            log::warn!("could not save karma history: {err}");
        }
    })
    .detach();
}

/// `name`'s readings, oldest first, once there are two days to compare.
pub fn days(name: &str, cx: &App) -> Option<Vec<(i64, i64)>> {
    cx.try_global::<History>().filter(|h| h.name == name && h.days.len() > 1).map(|h| h.days.clone())
}

/// Demo mode: `"karma": [[30, 7900], [14, 8100], [0, 8421]]` (days ago, karma) for the Inbox name.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let (Some(name), Some(days)) = (app.get("inbox").and_then(|v| v.as_str()), app.get("karma").and_then(|v| v.as_array())) else { return };
    let now = hn_cache::now();
    for day in days {
        if let (Some(ago), Some(karma)) = (day.get(0).and_then(|v| v.as_i64()), day.get(1).and_then(|v| v.as_i64())) {
            record(name, karma, now - ago * DAY, cx);
        }
    }
}

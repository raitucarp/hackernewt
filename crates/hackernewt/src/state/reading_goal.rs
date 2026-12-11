//! A daily reading goal: how many stories you mean to read a day (off at
//! first). History's "Your reading" shows today's progress, and opening
//! the story that meets it says so, once a day. Today is this computer's
//! day; a story counts on its last visit, as in the reading stats.

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Global};

use super::{AppState, reading, reading_stats};

const KEY: &str = "reading_goal";
/// The goals to pick from; 0 is off.
pub const CHOICES: [u32; 4] = [0, 3, 5, 10];

#[derive(Default)]
struct Goal {
    stories: u32,
    /// The last day (stories read by then) the goal was met and said so.
    said_on: Option<i64>,
}

impl Global for Goal {}

pub fn init(cx: &mut App) {
    let stories = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(Goal { stories, said_on: None });
}

/// Stories a day, or 0 when off.
pub fn get(cx: &App) -> u32 {
    cx.try_global::<Goal>().map_or(0, |g| g.stories)
}

pub fn set(stories: u32, cx: &mut App) {
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(KEY, &stories)
    {
        log::warn!("could not save the reading goal: {err}");
    }
    cx.default_global::<Goal>().stories = stories;
    cx.refresh_windows();
}

/// Demo mode: `"reading_goal": 5`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    if let Some(n) = app.get("reading_goal").and_then(|v| v.as_u64()) {
        cx.default_global::<Goal>().stories = n as u32;
    }
}

/// Stories read today.
pub fn today(cx: &App) -> u32 {
    let visits: Vec<(i64, Option<String>)> = reading::history(cx).into_iter().map(|(_, m)| (m.at, None)).collect();
    reading_stats::of(&visits, hn_cache::now(), &jiff::tz::TimeZone::system()).days[reading_stats::DAYS - 1]
}

/// "3 of 5 today", "Goal met: 6 of 5 today", or nothing when off.
pub fn progress(read: u32, goal: u32) -> Option<String> {
    match goal {
        0 => None,
        g if read >= g => Some(format!("Goal met: {read} of {g} today")),
        g => Some(format!("{read} of {g} today")),
    }
}

/// The tray's line: "Daily goal: 3 of 5 today", "Daily goal met: 6 of 5
/// today", or nothing when off.
pub fn tray_line(read: u32, goal: u32) -> Option<String> {
    match goal {
        0 => None,
        g if read >= g => Some(format!("Daily goal met: {read} of {g} today")),
        g => Some(format!("Daily goal: {read} of {g} today")),
    }
}

/// The tray's line for today.
pub fn tray_now(cx: &App) -> Option<String> {
    let goal = get(cx);
    if goal == 0 { None } else { tray_line(today(cx), goal) }
}

/// After a visit: say so if it just met today's goal.
pub fn after_visit(cx: &mut App) {
    let goal = get(cx);
    if goal == 0 {
        return;
    }
    let read = today(cx);
    let day = hn_cache::now() / 86_400;
    let goal_state = cx.default_global::<Goal>();
    if read < goal || goal_state.said_on == Some(day) {
        return;
    }
    goal_state.said_on = Some(day);
    let said = format!("Daily goal met: {read} {} read today", crate::util::format::noun(read as usize, "story", "stories"));
    // Visits are noted while a window is drawing: say it once that's done.
    cx.defer(move |cx| {
        if let Some(window) = cx.active_window().or_else(|| cx.windows().first().copied()) {
            let _ = window.update(cx, |_, window, cx| window.push_notification(said, cx));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_how_far_along_today_is() {
        assert_eq!(progress(2, 0), None);
        assert_eq!(progress(2, 5).as_deref(), Some("2 of 5 today"));
        assert_eq!(progress(6, 5).as_deref(), Some("Goal met: 6 of 5 today"));
        assert_eq!(tray_line(2, 5).as_deref(), Some("Daily goal: 2 of 5 today"));
        assert_eq!(tray_line(5, 5).as_deref(), Some("Daily goal met: 5 of 5 today"));
    }
}

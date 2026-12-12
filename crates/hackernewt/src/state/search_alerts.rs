//! Saved search alerts: when a pinned search (see `saved_searches`) finds
//! more new posts than it had at its last count, a system notification
//! says how many; clicking it runs the search. The first count after
//! starting only sets where to count from, so what came while HackerNewt
//! was closed shows as the panel's badge, not a burst of notifications.
//! A switch under Account turns them off, kept in the cache's settings;
//! each search's own bell in the left panel silences just that one (the
//! quiet ones are kept there too). Its badge still counts. With the
//! morning digest on (see `search_digest`), finds wait for it instead.

use std::collections::HashMap;

use gpui_kit::{App, Global, SystemNotification};

use super::{AppState, saved_searches};
use crate::util::format::noun;

const ON: &str = "search_alerts";
const TAG: &str = "search:";
const QUIET: &str = "search_alerts_quiet";

#[derive(Default)]
struct Alerts {
    on: bool,
    /// Each search's count as last seen this session.
    counts: HashMap<String, u64>,
    /// The searches whose bell is off, lowercased.
    quiet: Vec<String>,
}

impl Global for Alerts {}

pub fn init(cx: &mut App) {
    let store = AppState::hub(cx).store();
    let (on, quiet) = (store.setting(ON).unwrap_or(true), store.setting(QUIET).unwrap_or_default());
    cx.set_global(Alerts { on, counts: HashMap::new(), quiet });
}

/// Whether saved searches notify.
pub fn on(cx: &App) -> bool {
    cx.try_global::<Alerts>().is_none_or(|a| a.on)
}

pub fn set_on(on: bool, cx: &mut App) {
    cx.default_global::<Alerts>().on = on;
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(ON, &on)
    {
        log::warn!("could not save the saved-search alert switch: {err}");
    }
    cx.refresh_windows();
}

/// Whether `text`'s own bell is on.
pub fn rings(text: &str, cx: &App) -> bool {
    cx.try_global::<Alerts>().is_none_or(|a| !a.quiet.contains(&text.trim().to_lowercase()))
}

/// Turn `text`'s own bell off, or on again.
pub fn toggle_ring(text: &str, cx: &mut App) {
    let key = text.trim().to_lowercase();
    let alerts = cx.default_global::<Alerts>();
    match alerts.quiet.iter().position(|q| *q == key) {
        Some(ix) => drop(alerts.quiet.remove(ix)),
        None => alerts.quiet.push(key),
    }
    let quiet = alerts.quiet.clone();
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(QUIET, &quiet)
    {
        log::warn!("could not save the quiet saved searches: {err}");
    }
    cx.refresh_windows();
}

/// Show `quiet` searches with their bell off, for the demo.
pub fn set_demo(quiet: Vec<String>, cx: &mut App) {
    cx.default_global::<Alerts>().quiet = quiet;
}

/// How many are new to tell about, going from `before` to `now`.
pub fn news(before: Option<u64>, now: u64) -> u64 {
    before.map_or(0, |b| now.saturating_sub(b))
}

/// `text` now has `total` new posts: tell about the ones since last time.
pub fn counted(text: &str, total: u64, cx: &mut App) {
    if !cx.has_global::<Alerts>() {
        return;
    }
    let before = cx.global_mut::<Alerts>().counts.insert(text.to_string(), total);
    let new = news(before, total);
    if new == 0 || !on(cx) || !rings(text, cx) || crate::demo::get(cx).is_some() {
        return;
    }
    if super::search_digest::on(cx) {
        return super::search_digest::hold(text, new, cx);
    }
    let body = format!("{new} new {} your saved search. Click to see them.", noun(new as usize, "post matches", "posts match"));
    let note = SystemNotification { tag: format!("{TAG}{text}").into(), title: format!("New for “{text}”").into(), body: body.into(), actions: Vec::new() };
    crate::state::quiet::show(note, ("saved search", "saved searches"), cx);
}

/// Clicking a notification with `tag`: if it's a saved search's, run it
/// and say so.
pub fn open(tag: &str, cx: &mut App) -> bool {
    let Some(text) = tag.strip_prefix(TAG) else { return false };
    saved_searches::opened(text, cx);
    crate::panels::titlebar::ask(text.to_string(), cx);
    true
}

#[cfg(test)]
mod tests {
    #[test]
    fn tells_only_about_growth_after_the_first_count() {
        assert_eq!(super::news(None, 9), 0);
        assert_eq!(super::news(Some(2), 5), 3);
        assert_eq!(super::news(Some(5), 0), 0);
    }
}

//! Notes on days: a line of your own on a day of "Your year" ("flight to
//! Lisbon", "read the whole Rust thread"), set from History's day bar and
//! shown there, in the day's tooltip and as a ring round its square. Kept
//! on this computer only.

use std::collections::BTreeMap;

use gpui_kit::{App, AppContext as _, Global, Window};
use jiff::civil::Date;

use super::AppState;

const KEY: &str = "day_notes";
/// A line, not a diary.
pub const LONGEST: usize = 140;

#[derive(Default)]
/// Keyed by the day written out, "2026-12-09".
struct Notes(BTreeMap<String, String>);

impl Global for Notes {}

pub fn init(cx: &mut App) {
    let notes: BTreeMap<String, String> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(Notes(notes));
}

/// Every note, by day.
pub fn all(cx: &App) -> BTreeMap<Date, String> {
    cx.try_global::<Notes>().map(|n| n.0.iter().filter_map(|(day, text)| Some((day.parse().ok()?, text.clone()))).collect()).unwrap_or_default()
}

/// Your note on `day`, if any.
pub fn get(day: Date, cx: &App) -> Option<String> {
    cx.try_global::<Notes>().and_then(|n| n.0.get(&day.to_string()).cloned())
}

/// `text` on one line, at most [`LONGEST`] characters.
pub fn tidy(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(LONGEST).collect()
}

/// Set (or with empty text, remove) your note on `day`.
pub fn set(day: Date, text: &str, cx: &mut App) {
    let text = tidy(text);
    let notes = &mut cx.default_global::<Notes>().0;
    if text.is_empty() {
        notes.remove(&day.to_string());
    } else {
        notes.insert(day.to_string(), text);
    }
    let notes = notes.clone();
    cx.refresh_windows();
    if crate::demo::get(cx).is_some() {
        return;
    }
    let store = AppState::hub(cx).store().clone();
    cx.background_spawn(async move {
        if let Err(err) = store.set_setting(KEY, &notes) {
            log::warn!("could not save notes on days: {err}");
        }
    })
    .detach();
}

/// Ask for a note on `day`, prefilled with the current one.
pub fn edit(day: Date, window: &mut Window, cx: &mut App) {
    let current = get(day, cx).unwrap_or_default();
    let title = format!("{} note for {}", if current.is_empty() { "Add a" } else { "Edit the" }, day.strftime("%A, %B %-d"));
    crate::ui::name_prompt::ask(title, &current, "Only you see it, on History", "Save note", move |text, _, cx| set(day, &text, cx), window, cx);
}

/// Demo mode: `"day_notes": { "3": "Flight to Lisbon" }`, keyed by days ago.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(notes) = app.get("day_notes").and_then(|v| v.as_object()) else { return };
    let Ok(now) = jiff::Timestamp::from_second(hn_cache::now()) else { return };
    let today = now.to_zoned_datetime(jiff::tz::TimeZone::system()).date();
    let notes =
        notes.iter().filter_map(|(ago, text)| Some((today.checked_sub(jiff::Span::new().days(ago.parse::<i64>().ok()?)).ok()?.to_string(), tidy(text.as_str()?)))).collect();
    cx.set_global(Notes(notes));
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_note_is_one_short_line() {
        assert_eq!(super::tidy("  flight\n to   Lisbon "), "flight to Lisbon");
        assert_eq!(super::tidy(&"x".repeat(300)).len(), super::LONGEST);
    }
}

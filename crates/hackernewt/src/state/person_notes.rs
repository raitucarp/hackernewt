//! Private notes on people: a short label of your own ("met at RustConf",
//! "works on Postgres") shown next to their name everywhere and on their
//! hover card. Kept on this computer only.

use std::collections::BTreeMap;

use gpui_kit::{App, AppContext as _, Global};

use super::AppState;

const KEY: &str = "person_notes";
/// Notes are labels, not essays.
pub const LONGEST: usize = 80;

#[derive(Default)]
struct Notes(BTreeMap<String, String>);

impl Global for Notes {}

pub fn init(cx: &mut App) {
    let notes: BTreeMap<String, String> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(Notes(notes));
}

/// Your note on `name`, if any.
pub fn get(name: &str, cx: &App) -> Option<String> {
    cx.try_global::<Notes>().and_then(|n| n.0.get(&name.to_lowercase()).cloned())
}

/// Set (or with empty text, remove) your note on `name`.
pub fn set(name: &str, text: &str, cx: &mut App) {
    let text: String = text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(LONGEST).collect();
    let mut notes = cx.try_global::<Notes>().map(|n| n.0.clone()).unwrap_or_default();
    if text.is_empty() {
        notes.remove(&name.to_lowercase());
    } else {
        notes.insert(name.to_lowercase(), text);
    }
    cx.set_global(Notes(notes.clone()));
    cx.refresh_windows();
    let store = AppState::hub(cx).store().clone();
    cx.background_spawn(async move {
        if let Err(err) = store.set_setting(KEY, &notes) {
            log::warn!("could not save notes on people: {err}");
        }
    })
    .detach();
}

/// Ask for a note on `name` (prefilled with the current one).
pub fn edit(name: &str, window: &mut gpui_kit::Window, cx: &mut App) {
    let current = get(name, cx).unwrap_or_default();
    let who = name.to_string();
    let title = if current.is_empty() {
        format!("Add a note on @{name}")
    } else {
        format!("Edit your note on @{name}")
    };
    crate::ui::name_prompt::ask(title, &current, "Only you see it, next to their name", "Save note", move |text, _, cx| set(&who, &text, cx), window, cx);
}

/// Demo mode: `"person_notes": { "oskarv": "Postgres person" }`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(notes) = app.get("person_notes").and_then(|v| v.as_object()) else { return };
    let notes = notes.iter().filter_map(|(name, text)| Some((name.to_lowercase(), text.as_str()?.to_string()))).collect();
    cx.set_global(Notes(notes));
}

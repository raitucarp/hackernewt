//! Pinned threads: stories you keep at the top of the left panel, newest
//! pin first, at most [`MOST`]. Kept in the cache's settings with their
//! titles, so the rows read right before the stories load.

use gpui_kit::{App, Global};
use hn_api::{Item, ItemId};
use serde::{Deserialize, Serialize};

use super::AppState;

const KEY: &str = "pinned_threads";
/// Pins kept; pinning another drops the oldest.
pub const MOST: usize = 8;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pin {
    pub id: ItemId,
    pub title: String,
}

#[derive(Default)]
pub struct Pinned(pub Vec<Pin>);

impl Global for Pinned {}

pub fn init(cx: &mut App) {
    let pins: Vec<Pin> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    let ids: Vec<ItemId> = pins.iter().map(|p| p.id).collect();
    cx.set_global(Pinned(pins));
    AppState::items(cx).update(cx, |store, cx| store.ensure(ids, cx));
}

pub fn list(cx: &App) -> &[Pin] {
    cx.try_global::<Pinned>().map_or(&[], |p| &p.0)
}

pub fn is_pinned(id: ItemId, cx: &App) -> bool {
    list(cx).iter().any(|p| p.id == id)
}

/// Pin `story` to the left panel, or unpin it; says what happened.
pub fn toggle(story: &Item, cx: &mut App) -> &'static str {
    let pins = &mut cx.default_global::<Pinned>().0;
    let said = if let Some(at) = pins.iter().position(|p| p.id == story.id) {
        pins.remove(at);
        "Unpinned"
    } else {
        pins.insert(0, Pin { id: story.id, title: story.title().to_string() });
        pins.truncate(MOST);
        "Pinned to the top of the left panel"
    };
    save(cx);
    said
}

/// Unpin by id (the row's ×).
pub fn unpin(id: ItemId, cx: &mut App) {
    cx.default_global::<Pinned>().0.retain(|p| p.id != id);
    save(cx);
}

fn save(cx: &mut App) {
    let pins = list(cx).to_vec();
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(KEY, &pins)
    {
        log::warn!("could not save pinned threads: {err}");
    }
    cx.refresh_windows();
}

/// The demo's pins: `"app": { "pinned": [story id, …] }`; the rows take
/// the stories' titles as they load.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(ids) = app.get("pinned").and_then(|v| serde_json::from_value::<Vec<ItemId>>(v.clone()).ok()) else { return };
    cx.set_global(Pinned(ids.iter().map(|id| Pin { id: *id, title: String::new() }).collect()));
    AppState::items(cx).update(cx, |store, cx| store.ensure(ids, cx));
}

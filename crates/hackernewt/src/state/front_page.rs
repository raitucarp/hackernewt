//! Front-page history for the app (see `hn_cache::front_page`): each
//! story's record is read from the cache once, when a thread asks, and
//! kept here; the view repaints when it arrives.

use std::collections::HashMap;

use gpui_kit::{App, Global};
use hn_api::ItemId;
use hn_cache::FrontPage;

use super::AppState;

/// Records read so far; `None` = asked, or never on the front page.
#[derive(Default)]
struct Known(HashMap<ItemId, Option<FrontPage>>);

impl Global for Known {}

/// `story`'s record, asking the cache the first time.
pub fn get(story: ItemId, cx: &mut App) -> Option<FrontPage> {
    if let Some(known) = cx.try_global::<Known>().and_then(|k| k.0.get(&story)) {
        return *known;
    }
    cx.default_global::<Known>().0.insert(story, None);
    let task = AppState::hub(cx).front_page(story);
    cx.spawn(async move |cx| {
        if let Some(record) = task.await {
            cx.update(|cx| {
                cx.default_global::<Known>().0.insert(story, Some(record));
                cx.refresh_windows();
            });
        }
    })
    .detach();
    None
}

/// The demo's records: `"app": { "front_page": { "id": { "first": hours ago,
/// "last": hours ago, "best": 1, "rank": 3, "stayed": hours } } }`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(map) = app.get("front_page").and_then(|v| v.as_object()) else { return };
    let now = hn_cache::now();
    let hours = |v: &serde_json::Value, key: &str| (v.get(key).and_then(|h| h.as_f64()).unwrap_or(0.) * 3600.) as i64;
    let mut known = Known::default();
    for (id, v) in map {
        let Ok(id) = id.parse::<ItemId>() else { continue };
        let rank = |key: &str| v.get(key).and_then(|r| r.as_u64()).unwrap_or(1) as u32;
        let record = FrontPage { first: now - hours(v, "first"), last: now - hours(v, "last"), best: rank("best"), rank: rank("rank"), stayed: hours(v, "stayed") };
        known.0.insert(id, Some(record));
    }
    cx.set_global(known);
}

//! Read later: a queue of stories to come back to, kept as a collection of
//! its own ("Read later", in Saved too). Like anything saved, a queued
//! story's whole thread and its article are fetched at once and kept, so it
//! reads offline. The left panel counts the ones you haven't opened yet.

use gpui_kit::App;
use hn_api::Item;

use super::{collections, reading};

/// The collection's id in `collections.json`.
pub const ID: &str = "read-later";
const NAME: &str = "Read later";

/// Whether `id` is queued.
pub fn queued(id: hn_api::ItemId, cx: &App) -> bool {
    cx.has_global::<collections::Collections>() && collections::library(cx).holds(ID, id)
}

/// Queued stories you haven't opened, and all of them.
pub fn counts(cx: &App) -> (usize, usize) {
    let Some(queue) = collections::library(cx).get(ID) else { return (0, 0) };
    let unread = queue.items.iter().filter(|b| reading::mark(b.id, cx).is_none()).count();
    (unread, queue.items.len())
}

/// Queued stories you haven't opened, in the queue's order.
pub fn unread(cx: &App) -> Vec<hn_api::ItemId> {
    let Some(queue) = collections::library(cx).get(ID) else { return Vec::new() };
    queue.items.iter().map(|b| b.id).filter(|id| reading::mark(*id, cx).is_none()).collect()
}

/// The unread story queued longest ago, with its title: what the tray's
/// Next up opens.
pub fn next_up(cx: &App) -> Option<(hn_api::ItemId, String)> {
    let queue = collections::library(cx).get(ID)?;
    let next = queue.items.iter().filter(|b| reading::mark(b.id, cx).is_none()).min_by_key(|b| b.added)?;
    let stored = super::AppState::items(cx).read(cx).get(next.id).map(|i| i.title().to_string());
    let title = Some(next.title.clone()).filter(|t| !t.is_empty()).or(stored).unwrap_or_else(|| format!("Story {}", next.id));
    Some((next.id, title))
}

/// Demo mode: `"read_later": [ids]`, newest first.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(ids) = app.get("read_later").and_then(|v| v.as_array()) else { return };
    let ids: Vec<hn_api::ItemId> = ids.iter().filter_map(|v| v.as_u64()).collect();
    collections::update(cx, |lib| {
        if lib.get(ID).is_none() {
            lib.create(NAME);
        }
        for (n, id) in ids.iter().enumerate().rev() {
            let mark = collections::Bookmark { id: *id, added: hn_cache::now() - 3600 * n as i64, title: String::new(), by: String::new() };
            lib.toggle(ID, mark);
        }
    });
}

/// Queue `item`, or take it out of the queue; says which.
pub fn toggle(item: &Item, cx: &mut App) -> String {
    if collections::library(cx).get(ID).is_none() {
        collections::update(cx, |lib| {
            // Made on first use; its id comes out as `read-later`.
            if lib.get(ID).is_none() {
                lib.create(NAME);
            }
        });
    }
    let title = item.title().to_string();
    if collections::toggle_in(ID, item, cx) {
        format!("Queued to read later: {title}")
    } else {
        format!("Taken off Read later: {title}")
    }
}

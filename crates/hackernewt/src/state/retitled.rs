//! Retitled stories: when a story's title comes back different from the
//! copy HackerNewt had (from the cache, or loaded earlier), the earlier
//! title is kept, as edited comments keep their earlier text. Such a story
//! shows a **Retitled** chip; resting on it shows what it was called. Kept
//! in the cache's settings, the latest few hundred, for a month.

use std::collections::HashMap;

use gpui_kit::{App, AppContext as _, BorrowAppContext as _, Global};
use hn_api::{Item, ItemId};

use super::AppState;
use super::edits::Edit;

const KEY: &str = "retitled";
/// Titles kept at most, and for how long.
const MOST: usize = 300;
const MONTH: i64 = 30 * 86_400;

#[derive(Default)]
struct Retitled(HashMap<ItemId, Edit>);

impl Global for Retitled {}

pub fn init(cx: &mut App) {
    let now = hn_cache::now();
    let saved: Vec<(ItemId, Edit)> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(Retitled(saved.into_iter().filter(|(_, e)| now - e.seen < MONTH).collect()));
}

/// The title story `id` had before it changed, if it did.
pub fn before(id: ItemId, cx: &App) -> Option<String> {
    cx.try_global::<Retitled>()?.0.get(&id).map(|e| e.before.clone())
}

/// Whether `after` renames `before`: both have a title and it differs.
pub fn is_retitle(before: &Item, after: &Item) -> bool {
    let title = |i: &Item| i.title.clone().filter(|t| !t.trim().is_empty() && !i.deleted && !i.dead);
    matches!((title(before), title(after)), (Some(a), Some(b)) if a.trim() != b.trim())
}

/// `before` was replaced by `after`: keep the first title seen.
pub fn note(before: &Item, after: &Item, cx: &mut App) {
    if !is_retitle(before, after) || !cx.has_global::<Retitled>() {
        return;
    }
    let edit = Edit { before: before.title.clone().unwrap_or_default(), seen: hn_cache::now() };
    cx.update_global::<Retitled, _>(|list, _| {
        list.0.entry(after.id).or_insert(edit);
        if list.0.len() > MOST {
            let oldest = list.0.iter().min_by_key(|(_, e)| e.seen).map(|(id, _)| *id);
            oldest.map(|id| list.0.remove(&id));
        }
    });
    save(cx);
}

/// Every retitled story with its earlier title and when it was seen, latest first.
pub fn list(cx: &App) -> Vec<(ItemId, Edit)> {
    let mut all: Vec<(ItemId, Edit)> = cx.try_global::<Retitled>().map(|r| r.0.clone().into_iter().collect()).unwrap_or_default();
    all.sort_by_key(|(id, e)| std::cmp::Reverse((e.seen, *id)));
    all
}

/// Forget story `id`'s earlier title, or every one with `None`.
pub fn forget(id: Option<ItemId>, cx: &mut App) {
    cx.update_global::<Retitled, _>(|list, _| match id {
        Some(id) => drop(list.0.remove(&id)),
        None => list.0.clear(),
    });
    save(cx);
    cx.refresh_windows();
}

fn save(cx: &mut App) {
    if crate::demo::get(cx).is_some() {
        return;
    }
    let (store, list): (_, Vec<(ItemId, Edit)>) = (AppState::hub(cx).store().clone(), cx.global::<Retitled>().0.clone().into_iter().collect());
    cx.background_spawn(async move {
        if let Err(err) = store.set_setting(KEY, &list) {
            log::warn!("could not save retitled stories: {err}");
        }
    })
    .detach();
}

/// Demo mode: `"retitled": { "<id>": "the title before" }`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(map) = app.get("retitled").and_then(|v| v.as_object()) else { return };
    let seen = hn_cache::now() - 600;
    let list = map.iter().filter_map(|(id, v)| Some((id.parse().ok()?, Edit { before: v.as_str()?.to_string(), seen })));
    cx.set_global(Retitled(list.collect()));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn story(title: Option<&str>) -> Item {
        Item { id: 1, title: title.map(String::from), ..Item::default() }
    }

    #[test]
    fn only_a_changed_title_counts() {
        assert!(is_retitle(&story(Some("Old name")), &story(Some("New name"))));
        assert!(!is_retitle(&story(Some("Same")), &story(Some("Same "))));
        assert!(!is_retitle(&story(None), &story(Some("First title"))));
    }
}

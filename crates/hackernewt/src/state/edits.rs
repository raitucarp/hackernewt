//! Edited comments: when a comment's text comes back different from the
//! copy HackerNewt had (from the cache, or loaded earlier), the earlier
//! text is kept. Such a comment shows an **Edited** chip; clicking it
//! shows what changed, word by word. Kept in the cache's settings, the
//! latest few hundred, for a month.

use std::collections::HashMap;

use gpui_kit::{App, AppContext as _, BorrowAppContext as _, Global};
use hn_api::{Item, ItemId};
use serde::{Deserialize, Serialize};

use super::AppState;

const KEY: &str = "edits";
/// Edits kept at most, and for how long.
const MOST: usize = 300;
const MONTH: i64 = 30 * 86_400;

/// A comment's text before it changed, and when the change was seen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Edit {
    pub before: String,
    pub seen: i64,
}

#[derive(Default)]
struct Edits(HashMap<ItemId, Edit>);

impl Global for Edits {}

pub fn init(cx: &mut App) {
    let now = hn_cache::now();
    let saved: Vec<(ItemId, Edit)> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(Edits(saved.into_iter().filter(|(_, e)| now - e.seen < MONTH).collect()));
}

/// The earlier text of comment `id`, if it changed since HackerNewt saw it.
pub fn get(id: ItemId, cx: &App) -> Option<Edit> {
    cx.try_global::<Edits>()?.0.get(&id).cloned()
}

/// Whether `after` is an edit of `before`: both have text and it differs.
pub fn is_edit(before: &Item, after: &Item) -> bool {
    let text = |i: &Item| i.text.clone().filter(|t| !t.trim().is_empty() && !i.deleted && !i.dead);
    matches!((text(before), text(after)), (Some(a), Some(b)) if a != b)
}

/// `before` was replaced by `after`: keep the earlier text if it was an
/// edit (the first text seen stays, through later edits).
pub fn note(before: &Item, after: &Item, cx: &mut App) {
    if !is_edit(before, after) || !cx.has_global::<Edits>() {
        return;
    }
    let edit = Edit { before: before.text.clone().unwrap_or_default(), seen: hn_cache::now() };
    cx.update_global::<Edits, _>(|edits, _| {
        edits.0.entry(after.id).or_insert(edit);
        if edits.0.len() > MOST {
            let oldest = edits.0.iter().min_by_key(|(_, e)| e.seen).map(|(id, _)| *id);
            oldest.map(|id| edits.0.remove(&id));
        }
    });
    let (store, list): (_, Vec<(ItemId, Edit)>) = (AppState::hub(cx).store().clone(), cx.global::<Edits>().0.clone().into_iter().collect());
    cx.background_spawn(async move {
        if let Err(err) = store.set_setting(KEY, &list) {
            log::warn!("could not save edited comments: {err}");
        }
    })
    .detach();
}

/// Demo mode: `"edits": { "<id>": "the text before" }`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(map) = app.get("edits").and_then(|v| v.as_object()) else { return };
    let seen = hn_cache::now() - 600;
    let edits = map.iter().filter_map(|(id, v)| Some((id.parse().ok()?, Edit { before: v.as_str()?.to_string(), seen })));
    cx.set_global(Edits(edits.collect()));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn comment(text: Option<&str>, deleted: bool) -> Item {
        Item { id: 1, text: text.map(String::from), deleted, ..Item::default() }
    }

    #[test]
    fn only_changed_text_is_an_edit() {
        assert!(is_edit(&comment(Some("old"), false), &comment(Some("new"), false)));
        assert!(!is_edit(&comment(Some("same"), false), &comment(Some("same"), false)));
        assert!(!is_edit(&comment(Some("gone soon"), false), &comment(None, true)));
        assert!(!is_edit(&comment(None, false), &comment(Some("first text"), false)));
    }
}

//! Unsent replies, by the post they answer: leaving a thread keeps what
//! was typed, and coming back finds it in the box. Kept while HackerNewt
//! runs; a sent reply clears its draft.

use std::collections::HashMap;

use gpui_kit::{App, Global};
use hn_api::ItemId;

#[derive(Default)]
struct Drafts(HashMap<ItemId, String>);

impl Global for Drafts {}

/// What was typed in reply to `parent`, if anything.
pub fn get(parent: ItemId, cx: &App) -> Option<String> {
    cx.try_global::<Drafts>().and_then(|d| d.0.get(&parent)).cloned()
}

/// Keep `text` as the draft for `parent`; blank text forgets it.
pub fn put(parent: ItemId, text: &str, cx: &mut App) {
    let drafts = &mut cx.default_global::<Drafts>().0;
    if text.trim().is_empty() {
        drafts.remove(&parent);
    } else {
        drafts.insert(parent, text.to_string());
    }
}

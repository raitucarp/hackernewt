//! Unsent replies, by the post they answer: leaving a thread keeps what
//! was typed, and coming back finds it in the box, even after a restart.
//! Saved a few seconds after typing stops; a sent reply clears its draft.
//! The newest 50 are kept, for 30 days.

use std::collections::HashMap;
use std::time::Duration;

use gpui_kit::{App, AppContext as _, BorrowAppContext as _, Global};
use hn_api::ItemId;
use serde::{Deserialize, Serialize};

use super::AppState;

const KEY: &str = "reply_drafts";
const KEEP: usize = 50;
const FOR: i64 = 30 * 24 * 3600;
const SAVE_EVERY: Duration = Duration::from_secs(3);

#[derive(Clone, Serialize, Deserialize)]
pub struct Draft {
    pub text: String,
    /// When it was last typed in.
    pub at: i64,
}

#[derive(Default)]
struct Drafts {
    by_parent: HashMap<ItemId, Draft>,
    dirty: bool,
}

impl Global for Drafts {}

pub fn init(cx: &mut App) {
    let saved: Vec<(ItemId, Draft)> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    let fresh = hn_cache::now() - FOR;
    cx.set_global(Drafts { by_parent: saved.into_iter().filter(|(_, d)| d.at >= fresh).collect(), dirty: false });
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(SAVE_EVERY).await;
            cx.update(save);
        }
    })
    .detach();
}

/// What was typed in reply to `parent`, if anything.
pub fn get(parent: ItemId, cx: &App) -> Option<String> {
    cx.try_global::<Drafts>().and_then(|d| d.by_parent.get(&parent)).map(|d| d.text.clone())
}

/// Every draft, newest first, for the command palette.
pub fn all(cx: &App) -> Vec<(ItemId, Draft)> {
    let mut all: Vec<(ItemId, Draft)> = cx.try_global::<Drafts>().map(|d| d.by_parent.iter().map(|(id, d)| (*id, d.clone())).collect()).unwrap_or_default();
    all.sort_by_key(|(_, d)| std::cmp::Reverse(d.at));
    all
}

/// Keep `text` as the draft for `parent`; blank text forgets it.
pub fn put(parent: ItemId, text: &str, cx: &mut App) {
    let drafts = cx.default_global::<Drafts>();
    if text.trim().is_empty() {
        drafts.dirty |= drafts.by_parent.remove(&parent).is_some();
    } else {
        drafts.by_parent.insert(parent, Draft { text: text.to_string(), at: hn_cache::now() });
        drafts.dirty = true;
    }
}

fn save(cx: &mut App) {
    if cx.try_global::<Drafts>().is_none_or(|d| !d.dirty) || crate::demo::get(cx).is_some() {
        return;
    }
    let mut list = all(cx);
    list.truncate(KEEP);
    cx.update_global::<Drafts, _>(|d, _| {
        d.dirty = false;
        d.by_parent = list.iter().cloned().collect();
    });
    let store = AppState::hub(cx).store().clone();
    cx.background_spawn(async move {
        if let Err(err) = store.set_setting(KEY, &list) {
            log::warn!("could not save reply drafts: {err}");
        }
    })
    .detach();
}

/// Demo mode: `"drafts": { "<parent id>": "text" }`, typed a while ago.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(map) = app.get("drafts").and_then(|v| v.as_object()) else { return };
    for (n, (id, text)) in map.iter().enumerate() {
        if let (Ok(id), Some(text)) = (id.parse(), text.as_str()) {
            let at = hn_cache::now() - 1800 - n as i64 * 600;
            cx.default_global::<Drafts>().by_parent.insert(id, Draft { text: text.to_string(), at });
        }
    }
}

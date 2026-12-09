//! Reading history: which stories were opened and how many comments they
//! had then. Feeds dim read titles and show "+N new" for fresh comments.

use std::collections::HashMap;

use gpui_kit::{App, AppContext as _, Global};
use hn_api::{Item, ItemId};
use hn_cache::ReadMark;

use super::AppState;

#[derive(Default)]
struct Reading(HashMap<ItemId, ReadMark>);

impl Global for Reading {}

pub fn init(cx: &mut App) {
    let marks = AppState::hub(cx).store().read_marks();
    log::info!("{} stories in reading history", marks.len());
    cx.set_global(Reading(marks));
}

/// The last visit to `id`, if any.
pub fn mark(id: ItemId, cx: &App) -> Option<ReadMark> {
    cx.try_global::<Reading>().and_then(|r| r.0.get(&id).copied())
}

/// Remember a visit to a story. Comments are not tracked on their own.
/// Mark the loaded stories among `ids` read; returns how many weren't yet.
pub fn mark_all(ids: &[hn_api::ItemId], cx: &mut App) -> usize {
    let items: Vec<Item> = AppState::items(cx).read(cx).many(ids);
    let fresh = items.iter().filter(|item| item.parent.is_none() && mark(item.id, cx).is_none()).count();
    items.iter().for_each(|item| mark_read(item, cx));
    fresh
}

pub fn mark_read(item: &Item, cx: &mut App) {
    if item.parent.is_some() || !cx.has_global::<Reading>() {
        return;
    }
    let seen = u32::try_from(item.descendants.max(0)).unwrap_or(u32::MAX);
    if mark(item.id, cx).is_some_and(|m| m.seen == seen) {
        return;
    }
    let (id, store) = (item.id, AppState::hub(cx).store().clone());
    cx.global_mut::<Reading>().0.insert(id, ReadMark { at: hn_cache::now(), seen });
    cx.background_spawn(async move {
        if let Err(err) = store.mark_read(id, seen) {
            log::warn!("could not save read mark for {id}: {err}");
        }
    })
    .detach();
    cx.refresh_windows();
}

/// Demo mode: stories read before, so threads show what is new since.
pub fn set_demo(visits: &[(ItemId, ReadMark)], cx: &mut App) {
    if cx.has_global::<Reading>() {
        cx.global_mut::<Reading>().0.extend(visits.iter().copied());
    }
}

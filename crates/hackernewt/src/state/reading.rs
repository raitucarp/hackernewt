//! Reading history: which stories were opened and how many comments they
//! had then. Feeds dim read titles and show "+N new" for fresh comments.

use std::collections::HashMap;

use gpui_kit::{App, AppContext as _, Global};
use hn_api::{Item, ItemId};
use hn_cache::ReadMark;

use super::AppState;

#[derive(Default)]
pub struct Reading(HashMap<ItemId, ReadMark>);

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

/// Mark the loaded stories among `ids` read; returns how many weren't yet.
pub fn mark_all(ids: &[hn_api::ItemId], cx: &mut App) -> usize {
    let items: Vec<Item> = AppState::items(cx).read(cx).many(ids);
    let fresh = items.iter().filter(|item| item.parent.is_none() && mark(item.id, cx).is_none()).count();
    items.iter().for_each(|item| mark_read(item, cx));
    fresh
}

/// Remember a visit to a story. Comments are not tracked on their own.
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
    super::reading_goal::after_visit(cx);
    cx.refresh_windows();
}

/// How many stories you've read.
pub fn count(cx: &App) -> usize {
    cx.try_global::<Reading>().map_or(0, |r| r.0.len())
}

/// Every visit, the latest first.
pub fn history(cx: &App) -> Vec<(ItemId, ReadMark)> {
    let mut all: Vec<(ItemId, ReadMark)> = cx.try_global::<Reading>().map(|r| r.0.iter().map(|(id, m)| (*id, *m)).collect()).unwrap_or_default();
    all.sort_by_key(|(id, m)| (std::cmp::Reverse(m.at), *id));
    all
}

/// Forget the visit to `id`, or with `mark` put it back as it was.
pub fn set(id: ItemId, mark: Option<ReadMark>, cx: &mut App) {
    if !cx.has_global::<Reading>() {
        return;
    }
    let store = AppState::hub(cx).store().clone();
    match mark {
        Some(mark) => cx.global_mut::<Reading>().0.insert(id, mark),
        None => cx.global_mut::<Reading>().0.remove(&id),
    };
    cx.background_spawn(async move {
        let saved = match mark {
            Some(mark) => store.put_read(id, mark),
            None => store.forget_read(id),
        };
        if let Err(err) = saved {
            log::warn!("could not change read mark for {id}: {err}");
        }
    })
    .detach();
    cx.refresh_windows();
}

/// Add visits from elsewhere (an imported file); a story already here
/// keeps the later visit. Returns how many were added or moved later.
pub fn merge(visits: Vec<(ItemId, ReadMark)>, cx: &mut App) -> usize {
    if !cx.has_global::<Reading>() {
        return 0;
    }
    let reading = &mut cx.global_mut::<Reading>().0;
    let newer: Vec<(ItemId, ReadMark)> = visits.into_iter().filter(|(id, m)| reading.get(id).is_none_or(|old| old.at < m.at)).collect();
    reading.extend(newer.iter().copied());
    let (store, n) = (AppState::hub(cx).store().clone(), newer.len());
    if crate::demo::get(cx).is_none() {
        cx.background_spawn(async move {
            for (id, mark) in newer {
                if let Err(err) = store.put_read(id, mark) {
                    log::warn!("could not save imported read mark for {id}: {err}");
                }
            }
        })
        .detach();
    }
    cx.refresh_windows();
    n
}

/// Demo mode: stories read before, so threads show what is new since.
pub fn set_demo(visits: &[(ItemId, ReadMark)], cx: &mut App) {
    if cx.has_global::<Reading>() {
        cx.global_mut::<Reading>().0.extend(visits.iter().copied());
    }
}

//! Pinned tabs kept between runs: their threads, in pin order, in the
//! cache's settings. They open again at the front of the strip on the
//! next start, their stories loading in the background. Other tabs still
//! last for the session only.

use gpui_kit::App;
use hn_api::ItemId;

use super::super::AppState;
use super::Tabs;

const KEY: &str = "pinned_tabs";

/// Open the tabs pinned last time.
pub fn init(cx: &mut App) {
    let ids: Vec<ItemId> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    if ids.is_empty() {
        return;
    }
    cx.set_global(Tabs { open: ids.clone(), pinned: ids.clone(), ..Tabs::default() });
    AppState::items(cx).update(cx, |store, cx| store.ensure(ids, cx));
}

/// Remember the pins as they are now. The demo keeps its own.
pub(super) fn save(cx: &App) {
    if crate::demo::get(cx).is_some() {
        return;
    }
    let ids = cx.try_global::<Tabs>().map(|t| t.pinned.clone()).unwrap_or_default();
    if let Err(err) = AppState::hub(cx).store().set_setting(KEY, &ids) {
        log::warn!("could not save the pinned tabs: {err}");
    }
}

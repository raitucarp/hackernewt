//! Saved posts read offline: the cache is told which items are saved, so
//! pruning and Clear cache keep their threads, and saving a post loads its
//! whole thread and keeps its article.

use gpui_kit::{App, AppContext as _};
use hn_api::Item;

use super::library;
use crate::state::{AppState, articles};

/// Tell the cache which items are saved now, and drop the articles of
/// stories that are not.
pub(super) fn record(cx: &mut App) {
    let ids = library(cx).all().iter().map(|b| b.id).collect();
    AppState::hub(cx).set_saved(ids);
    articles::tidy(cx);
}

/// `item` was just saved: load its thread and keep its article.
pub(super) fn keep(item: &Item, cx: &mut App) {
    articles::keep(item, cx);
    let (id, load) = (item.id, AppState::hub(cx).load_thread(item.id));
    cx.background_spawn(async move {
        let n = load.await;
        log::info!("saved {id}: {n} items of its thread are in the cache");
    })
    .detach();
}

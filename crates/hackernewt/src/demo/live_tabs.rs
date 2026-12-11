//! Live updates, acted out: in the demo nothing new ever arrives, so a
//! thread left open in a tab gets a few new comments a moment after you
//! leave it, once, and its tab can say how many. The feed reloading the
//! story would undo that, so the count is put back when it drops.

use std::collections::HashMap;
use std::time::Duration;

use gpui_kit::App;
use hn_api::ItemId;

use crate::state::{AppState, Route, tabs};

/// Every second and a half, add comments to tabs left since the last time.
pub fn start(cx: &mut App) {
    cx.spawn(async move |cx| {
        // Each tab's comment count with the made-up comments in it.
        let mut target: HashMap<ItemId, i64> = HashMap::new();
        loop {
            cx.background_executor().timer(Duration::from_millis(1500)).await;
            cx.update(|cx| {
                let shown = match AppState::nav(cx).read(cx).current() {
                    Route::Item(id) => Some(*id),
                    _ => None,
                };
                let store = AppState::items(cx).clone();
                let ids: Vec<ItemId> = tabs::list(cx).into_iter().filter(|id| Some(*id) != shown || target.contains_key(id)).collect();
                let more: Vec<_> = ids
                    .into_iter()
                    .filter_map(|id| store.read(cx).get(id).cloned())
                    .filter_map(|mut item| {
                        let want = *target.entry(item.id).or_insert(item.descendants + 2 + (item.id % 4) as i64);
                        (item.descendants < want).then(|| {
                            item.descendants = want;
                            item
                        })
                    })
                    .collect();
                if !more.is_empty() {
                    store.update(cx, |store, cx| store.insert(more, cx));
                }
            });
        }
    })
    .detach();
}

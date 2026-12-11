//! New since Catch up: when a Catch up run reaches its last thread, the
//! comment count of every watched story is noted, with the time. From then
//! on the Watching row and page say how many comments came since, across
//! the stories watched then, until the next run ends. Kept in the cache's
//! settings.

use std::collections::BTreeMap;

use gpui_kit::{App, Global};
use hn_api::ItemId;
use serde::{Deserialize, Serialize};

use super::{AppState, watching};

const KEY: &str = "caught_up";

#[derive(Clone, Default, Serialize, Deserialize)]
struct CaughtUp {
    /// When the last run ended (Unix seconds); 0 before the first.
    at: i64,
    /// Each watched story's comment count then.
    counts: BTreeMap<ItemId, i64>,
}

impl Global for CaughtUp {}

pub fn init(cx: &mut App) {
    let kept: CaughtUp = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(kept);
}

/// Note every watched story's comment count now.
pub fn note(cx: &mut App) {
    let store = AppState::items(cx).read(cx);
    let counts = watching::list(cx).ids().into_iter().filter_map(|id| Some((id, store.get(id)?.descendants))).collect();
    let done = CaughtUp { at: hn_cache::now(), counts };
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(KEY, &done)
    {
        log::warn!("could not save the end of Catch up: {err}");
    }
    cx.set_global(done);
}

/// Comments posted since, over the counts then and now.
pub fn added(then: &BTreeMap<ItemId, i64>, now: impl IntoIterator<Item = (ItemId, i64)>) -> i64 {
    now.into_iter().filter_map(|(id, n)| then.get(&id).map(|was| (n - was).max(0))).sum()
}

/// Comments on watched stories since the last Catch up ended, and when it
/// ended; nothing before the first.
pub fn since(cx: &App) -> Option<(i64, i64)> {
    let done = cx.try_global::<CaughtUp>().filter(|d| d.at > 0)?;
    let store = AppState::items(cx).read(cx);
    let now = watching::list(cx).ids().into_iter().filter_map(|id| Some((id, store.get(id)?.descendants)));
    Some((added(&done.counts, now), done.at))
}

/// Demo mode: `"caught_up": {"hours_ago": h, "counts": {"<id>": comments}}`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(done) = app.get("caught_up") else { return };
    let at = hn_cache::now() - (done.get("hours_ago").and_then(|v| v.as_f64()).unwrap_or(1.) * 3600.) as i64;
    let counts = done.get("counts").and_then(|v| v.as_object()).map(|m| m.iter().filter_map(|(id, n)| Some((id.parse().ok()?, n.as_i64()?))).collect()).unwrap_or_default();
    cx.set_global(CaughtUp { at, counts });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_only_stories_watched_then() {
        let then = BTreeMap::from([(1, 10), (2, 40)]);
        assert_eq!(added(&then, [(1, 14), (2, 40), (3, 99)]), 4);
        assert_eq!(added(&then, [(1, 8)]), 0);
    }
}

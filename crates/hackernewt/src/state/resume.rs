//! Where you stopped in each thread: how far into its replies you had
//! scrolled, and how many replies were shown. Opening the thread again
//! offers to go back there. Kept for the 300 threads read last; saved a
//! few seconds after it changes, not on every scroll.

use std::collections::HashMap;
use std::time::Duration;

use gpui_kit::{App, AppContext as _, BorrowAppContext as _, Global};
use hn_api::ItemId;
use serde::{Deserialize, Serialize};

use super::AppState;

const KEY: &str = "resume";
const KEEP: usize = 300;
const SAVE_EVERY: Duration = Duration::from_secs(10);
/// Less than this far into the replies is not worth offering.
pub const WORTH: f32 = 600.;

/// A place in a thread's replies.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    /// Pixels into the replies.
    pub offset: f32,
    /// Direct replies revealed then.
    pub shown: usize,
    /// When it was left there.
    pub at: i64,
}

#[derive(Default)]
struct Resume {
    spots: HashMap<ItemId, Spot>,
    dirty: bool,
}

impl Global for Resume {}

pub fn init(cx: &mut App) {
    let spots: Vec<(ItemId, Spot)> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(Resume { spots: spots.into_iter().collect(), dirty: false });
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(SAVE_EVERY).await;
            cx.update(save);
        }
    })
    .detach();
}

/// Where you stopped in `id`, if far enough in to be worth going back to.
pub fn get(id: ItemId, cx: &App) -> Option<Spot> {
    cx.try_global::<Resume>().and_then(|r| r.spots.get(&id).copied()).filter(|s| s.offset >= WORTH)
}

/// You are at `spot` in `id`'s replies now.
pub fn note(id: ItemId, offset: f32, shown: usize, cx: &mut App) {
    if !cx.has_global::<Resume>() {
        return;
    }
    cx.update_global::<Resume, _>(|r, _| {
        let moved = r.spots.get(&id).is_none_or(|s| (s.offset - offset).abs() > 40. || s.shown != shown);
        if moved {
            r.spots.insert(id, Spot { offset, shown, at: hn_cache::now() });
            r.dirty = true;
        }
    });
}

fn save(cx: &mut App) {
    let Some(r) = cx.try_global::<Resume>().filter(|r| r.dirty) else { return };
    let mut spots: Vec<(ItemId, Spot)> = r.spots.iter().map(|(id, s)| (*id, *s)).collect();
    spots.sort_by_key(|(_, s)| std::cmp::Reverse(s.at));
    spots.truncate(KEEP);
    cx.update_global::<Resume, _>(|r, _| {
        r.dirty = false;
        r.spots = spots.iter().copied().collect();
    });
    let store = AppState::hub(cx).store().clone();
    cx.background_spawn(async move {
        if let Err(err) = store.set_setting(KEY, &spots) {
            log::warn!("could not save reading places: {err}");
        }
    })
    .detach();
}

/// Demo mode: `"resume": { "47100001": { "offset": 1400, "shown": 6, "ago": 7200 } }`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(spots) = app.get("resume").and_then(|v| v.as_object()) else { return };
    for (id, spot) in spots {
        let (Ok(id), Some(offset)) = (id.parse::<ItemId>(), spot.get("offset").and_then(|v| v.as_f64())) else { continue };
        let shown = spot.get("shown").and_then(|v| v.as_u64()).unwrap_or(30) as usize;
        let ago = spot.get("ago").and_then(|v| v.as_i64()).unwrap_or(3600);
        cx.update_global::<Resume, _>(|r, _| r.spots.insert(id, Spot { offset: offset as f32, shown, at: hn_cache::now() - ago }));
    }
}

//! Quiet threads: a thread's header can hush its notifications for a day,
//! three days or a week. Until then nothing about it pops up: a watched
//! story's new comments, the poster's follow-ups, replies to you in it, or
//! mentions there. Badges and counts in the app go on as before. It ends
//! by itself; the header's button ends it sooner. Kept in the cache's
//! settings.

use std::collections::BTreeMap;

use gpui_kit::{App, Global};
use hn_api::ItemId;

use super::AppState;

const KEY: &str = "thread_quiet";

#[derive(Default)]
struct Quiet(BTreeMap<ItemId, i64>);

impl Global for Quiet {}

pub fn init(cx: &mut App) {
    let mut quiet: BTreeMap<ItemId, i64> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    quiet.retain(|_, until| *until > hn_cache::now());
    cx.set_global(Quiet(quiet));
}

/// When story `id` stops being quiet, if it is now.
pub fn until(id: ItemId, cx: &App) -> Option<i64> {
    cx.try_global::<Quiet>().and_then(|q| q.0.get(&id).copied()).filter(|until| *until > hn_cache::now())
}

/// Hush story `id` until `at`, or with `None` let it speak again.
pub fn set(id: ItemId, at: Option<i64>, cx: &mut App) {
    let quiet = &mut cx.default_global::<Quiet>().0;
    match at {
        Some(at) => quiet.insert(id, at),
        None => quiet.remove(&id),
    };
    quiet.retain(|_, until| *until > hn_cache::now());
    let quiet = quiet.clone();
    cx.refresh_windows();
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(KEY, &quiet)
    {
        log::warn!("could not save the quiet threads: {err}");
    }
}

/// The item a notification's tag ends with ("story:123", "reply:456").
pub fn tagged(tag: &str) -> Option<ItemId> {
    let digits = tag.rsplit(|c: char| !c.is_ascii_digit()).next()?;
    (!digits.is_empty() && digits.len() < tag.len()).then(|| digits.parse().ok()).flatten()
}

/// Whether a notification tagged `tag` is about a quiet thread.
pub fn hushes(tag: &str, cx: &App) -> bool {
    let Some(id) = tagged(tag) else { return false };
    if cx.try_global::<Quiet>().is_none_or(|q| q.0.is_empty()) {
        return false;
    }
    let story = AppState::items(cx).read(cx).story_of(id).map_or(id, |s| s.id);
    until(story, cx).is_some() || until(id, cx).is_some()
}

/// Demo mode: `"thread_quiet": { "47100001": 3 }`, days left.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(given) = app.get("thread_quiet").and_then(|v| v.as_object()) else { return };
    let now = hn_cache::now();
    let quiet = given.iter().filter_map(|(id, days)| Some((id.parse().ok()?, now + days.as_i64()? * 86_400))).collect();
    cx.set_global(Quiet(quiet));
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_the_item_a_tag_ends_with() {
        assert_eq!(super::tagged("story:47100001"), Some(47100001));
        assert_eq!(super::tagged("reply-123"), Some(123));
        assert_eq!(super::tagged("streak-nudge"), None);
        assert_eq!(super::tagged("12345"), None);
    }
}

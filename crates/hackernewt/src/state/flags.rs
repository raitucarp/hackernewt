//! Small on/off choices that need no store of their own (thread pages
//! showing every reply, the streak freeze, one morning digest for saved
//! searches, the year image's look, Following by posting hour), each kept in the cache's settings
//! under its own key. Unset keys read as the default the caller gives.

use std::collections::HashMap;

use gpui_kit::{App, Global};

use super::AppState;

/// Thread pages show every reply under a comment, one flat column.
pub const EVERY_REPLY: &str = "every_reply";
/// A day off a week keeps the reading streak.
pub const STREAK_FREEZE: &str = "streak_freeze";
/// Saved searches report once a morning, together.
pub const SEARCH_DIGEST: &str = "search_digest";
/// The year image is drawn light, or dark, whatever the theme.
pub const YEAR_LIGHT: &str = "year_image_light";
pub const YEAR_DARK: &str = "year_image_dark";
/// The year image is square, for social posts.
pub const YEAR_SQUARE: &str = "year_image_square";
/// Following orders people by when they usually post.
pub const FOLLOW_BY_HOUR: &str = "following_by_hour";

const KEYS: [&str; 7] = [EVERY_REPLY, STREAK_FREEZE, SEARCH_DIGEST, YEAR_LIGHT, YEAR_DARK, YEAR_SQUARE, FOLLOW_BY_HOUR];

#[derive(Default)]
struct Flags(HashMap<&'static str, bool>);

impl Global for Flags {}

pub fn init(cx: &mut App) {
    let store = AppState::hub(cx).store();
    let flags = KEYS.iter().filter_map(|key| store.setting::<bool>(key).map(|on| (*key, on))).collect();
    cx.set_global(Flags(flags));
}

/// `key`'s value, or `default` when it was never set.
pub fn get(key: &str, default: bool, cx: &App) -> bool {
    cx.try_global::<Flags>().and_then(|f| f.0.get(key).copied()).unwrap_or(default)
}

/// Sets `key`, saves it (not in the demo) and repaints.
pub fn set(key: &'static str, on: bool, cx: &mut App) {
    cx.default_global::<Flags>().0.insert(key, on);
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(key, &on)
    {
        log::warn!("could not save {key}: {err}");
    }
    cx.refresh_windows();
}

/// Demo mode: `"flags": { "streak_freeze": true }`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(given) = app.get("flags").and_then(|v| v.as_object()) else { return };
    let flags = KEYS.iter().filter_map(|key| given.get(*key).and_then(|v| v.as_bool()).map(|on| (*key, on))).collect();
    cx.set_global(Flags(flags));
}

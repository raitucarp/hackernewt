//! The tags you used last: opened from the palette, picked on Saved or
//! Highlights, or put on a saved post with the tag picker. The palette
//! lists them first while nothing is typed. The latest five, kept in the
//! cache's settings.

use gpui_kit::{App, Global};

use super::AppState;

const KEY: &str = "recent_tags";
const KEEP: usize = 5;

/// Where a tag lives: saved posts, or highlights.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum On {
    Saved,
    Highlights,
}

impl On {
    fn mark(self) -> &'static str {
        match self {
            On::Saved => "s:",
            On::Highlights => "h:",
        }
    }
}

#[derive(Default)]
struct Recent(Vec<String>);

impl Global for Recent {}

pub fn init(cx: &mut App) {
    let list = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(Recent(list));
}

/// `list` with `key` moved to the front, at most [`KEEP`] long.
pub fn bumped(mut list: Vec<String>, key: String) -> Vec<String> {
    list.retain(|k| !k.eq_ignore_ascii_case(&key));
    list.insert(0, key);
    list.truncate(KEEP);
    list
}

/// You just used `tag` on `on`.
pub fn note(on: On, tag: &str, cx: &mut App) {
    let list = bumped(cx.try_global::<Recent>().map(|r| r.0.clone()).unwrap_or_default(), format!("{}{tag}", on.mark()));
    cx.set_global(Recent(list.clone()));
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(KEY, &list)
    {
        log::warn!("could not save the recent tags: {err}");
    }
}

/// The tags used last, latest first.
pub fn list(cx: &App) -> Vec<(On, String)> {
    let all = cx.try_global::<Recent>().map(|r| r.0.as_slice()).unwrap_or_default();
    all.iter()
        .filter_map(|key| match key.split_at_checked(2)? {
            ("s:", tag) => Some((On::Saved, tag.to_string())),
            ("h:", tag) => Some((On::Highlights, tag.to_string())),
            _ => None,
        })
        .collect()
}

/// Demo mode: `"recent_tags": ["s:rust", "h:postgres"]`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(given) = app.get("recent_tags").and_then(|v| v.as_array()) else { return };
    cx.set_global(Recent(given.iter().filter_map(|v| Some(v.as_str()?.to_string())).collect()));
}

#[cfg(test)]
mod tests {
    #[test]
    fn keeps_the_latest_five_once_each() {
        let list = ["s:a", "s:b", "s:c", "s:d", "s:e"].map(String::from).to_vec();
        assert_eq!(super::bumped(list.clone(), "s:c".into()), ["s:c", "s:a", "s:b", "s:d", "s:e"]);
        assert_eq!(super::bumped(list, "h:z".into()), ["h:z", "s:a", "s:b", "s:c", "s:d"]);
    }
}

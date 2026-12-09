//! The searches you ran, newest first, kept between runs. A search counts
//! once you press Enter on it or open one of its results.

use gpui_kit::{App, AppContext as _};

use super::AppState;

const KEY: &str = "recent_searches";
/// Searches kept.
pub const MAX: usize = 8;

pub fn load(cx: &App) -> Vec<String> {
    let mut list: Vec<String> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    list.truncate(MAX);
    list
}

pub fn save(list: &[String], cx: &mut App) {
    let (store, list) = (AppState::hub(cx).store().clone(), list.to_vec());
    cx.background_spawn(async move {
        if let Err(err) = store.set_setting(KEY, &list) {
            log::warn!("could not save recent searches: {err}");
        }
    })
    .detach();
}

/// Put `text` first, dropping an older copy and the oldest past [`MAX`].
pub fn add(list: &mut Vec<String>, text: &str) {
    list.retain(|old| !old.eq_ignore_ascii_case(text));
    list.insert(0, text.to_string());
    list.truncate(MAX);
}

/// Demo mode: searches run before, saved before the search box loads them.
pub fn set_demo(list: &[String], cx: &App) {
    if let Err(err) = AppState::hub(cx).store().set_setting(KEY, &list) {
        log::warn!("demo recent searches: {err}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_first_without_repeats() {
        let mut list = vec!["rust".to_string(), "sqlite".to_string()];
        add(&mut list, "SQLite");
        assert_eq!(list, ["SQLite", "rust"]);
        for n in 0..10 {
            add(&mut list, &format!("q{n}"));
        }
        assert_eq!(list.len(), MAX);
        assert_eq!(list[0], "q9");
    }
}

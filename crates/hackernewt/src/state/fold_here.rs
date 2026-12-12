//! Fold words for one thread: like the fold words in Settings (see
//! `fold_words`), but only in the comments under one story. Added from a
//! story's right-click menu (Follow & mute ▸ Fold a word in this thread…),
//! listed over the thread's replies with × to take one off. Kept in the
//! cache's settings, by story.

use std::collections::BTreeMap;

use gpui_kit::{App, Global};
use hn_api::{Item, ItemId};

use super::AppState;
use super::filters::{Kind, clean};

const KEY: &str = "fold_words_thread";

#[derive(Default)]
struct FoldHere(BTreeMap<ItemId, Vec<String>>);

impl Global for FoldHere {}

pub fn init(cx: &mut App) {
    let kept = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(FoldHere(kept));
}

/// The words folded in `story`'s thread.
pub fn words(story: ItemId, cx: &App) -> Vec<String> {
    cx.try_global::<FoldHere>().and_then(|f| f.0.get(&story).cloned()).unwrap_or_default()
}

/// Words folded in single threads that aren't among `everywhere` yet,
/// with how many threads fold each: most first, then by word.
pub fn suggestions(everywhere: &[String], cx: &App) -> Vec<(String, usize)> {
    let Some(all) = cx.try_global::<FoldHere>() else { return Vec::new() };
    tally(all.0.values(), everywhere)
}

fn tally<'a>(threads: impl Iterator<Item = &'a Vec<String>>, everywhere: &[String]) -> Vec<(String, usize)> {
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for word in threads.flatten().filter(|w| !everywhere.contains(w)) {
        *count.entry(word).or_default() += 1;
    }
    let mut out: Vec<(String, usize)> = count.into_iter().map(|(w, n)| (w.to_string(), n)).collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    out
}

/// The story `item` is under, as far as its parents are loaded.
fn story_of(item: &Item, cx: &App) -> Option<ItemId> {
    AppState::items(cx).read(cx).story_of(item.parent?).map(|story| story.id)
}

/// The word folded in its thread that comment `item` holds, if any.
pub fn matches(item: &Item, cx: &App) -> Option<String> {
    let all = cx.try_global::<FoldHere>().filter(|f| !f.0.is_empty())?;
    let words = all.0.get(&story_of(item, cx)?)?;
    super::fold_words::find(item, words)
}

/// Fold `text` in `story`'s thread; says what happened.
pub fn add(story: ItemId, text: &str, cx: &mut App) -> Option<String> {
    let word = clean(Kind::Word, text)?;
    if words(story, cx).contains(&word) {
        return Some(format!("“{word}” already folds here"));
    }
    change(cx, |all| all.entry(story).or_default().push(word.clone()));
    Some(format!("Comments with “{word}” now fold in this thread"))
}

pub fn remove(story: ItemId, word: &str, cx: &mut App) {
    change(cx, |all| {
        if let Some(words) = all.get_mut(&story) {
            words.retain(|w| w != word);
        }
        all.retain(|_, words| !words.is_empty());
    });
}

fn change(cx: &mut App, edit: impl FnOnce(&mut BTreeMap<ItemId, Vec<String>>)) {
    edit(&mut cx.default_global::<FoldHere>().0);
    let all = cx.global::<FoldHere>().0.clone();
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(KEY, &all)
    {
        log::warn!("could not save a thread's fold words: {err}");
    }
    cx.refresh_windows();
}

/// Demo mode: `"fold_here": {"<story id>": ["word", ...]}`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(all) = app.get("fold_here").and_then(|v| v.as_object()) else { return };
    let words = |v: &serde_json::Value| v.as_array().map(|a| a.iter().filter_map(|w| w.as_str().map(str::to_lowercase)).collect()).unwrap_or_default();
    cx.set_global(FoldHere(all.iter().filter_map(|(id, v)| Some((id.parse().ok()?, words(v)))).collect()));
}

#[cfg(test)]
mod tests {
    #[test]
    fn suggests_words_folded_in_most_threads_first() {
        let threads = [vec!["search".to_string(), "rust".into()], vec!["search".into()], vec!["ai".into()]];
        let got = super::tally(threads.iter(), &["rust".to_string()]);
        assert_eq!(got, [("search".to_string(), 2), ("ai".to_string(), 1)]);
    }
}

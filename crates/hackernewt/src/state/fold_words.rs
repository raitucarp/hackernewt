//! Fold words: words that fold a comment into one line in threads, the way
//! "Fold one-line replies" does, without muting anything. Unlike a mute
//! rule's word, a fold word leaves stories alone: a story that mentions it
//! still shows in every feed; only comments holding it fold. Show opens
//! one for the session. Whole words, ignoring case; kept in the cache's
//! settings.

use gpui_kit::{App, Global};
use hn_api::Item;

use super::AppState;
use super::filters::{Kind, clean, has_words};

const KEY: &str = "fold_words";

#[derive(Default)]
struct FoldWords(Vec<String>);

impl Global for FoldWords {}

pub fn init(cx: &mut App) {
    let words: Vec<String> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(FoldWords(words));
}

/// The words, in the order added.
pub fn list(cx: &App) -> Vec<String> {
    cx.try_global::<FoldWords>().map(|f| f.0.clone()).unwrap_or_default()
}

/// The fold word in `words` a comment's text holds, if any.
pub fn find(item: &Item, words: &[String]) -> Option<String> {
    if !item.is_comment() || words.is_empty() {
        return None;
    }
    let text = crate::util::html::plain(item.text.as_deref().unwrap_or_default());
    words.iter().find(|w| has_words(&text, w)).cloned()
}

/// How many comments in `items` posted since `since` each of `words`
/// would fold, for a word's preview before it's added.
pub fn would_fold<'a>(words: &[String], items: impl Iterator<Item = &'a Item>, since: i64) -> Vec<usize> {
    let texts: Vec<String> = items.filter(|i| i.is_comment() && i.time >= since).map(|i| crate::util::html::plain(i.text.as_deref().unwrap_or_default())).collect();
    words.iter().map(|w| texts.iter().filter(|t| has_words(t, w)).count()).collect()
}

/// The fold word comment `item` holds, if any.
pub fn matches(item: &Item, cx: &App) -> Option<String> {
    find(item, &cx.try_global::<FoldWords>()?.0)
}

/// Add a word; says what happened.
pub fn add(text: &str, cx: &mut App) -> Option<String> {
    let word = clean(Kind::Word, text)?;
    if list(cx).contains(&word) {
        return Some(format!("“{word}” already folds comments"));
    }
    change(cx, |words| words.push(word.clone()));
    Some(format!("Comments with “{word}” now fold"))
}

pub fn remove(word: &str, cx: &mut App) {
    change(cx, |words| words.retain(|w| w != word));
}

fn change(cx: &mut App, edit: impl FnOnce(&mut Vec<String>)) {
    edit(&mut cx.default_global::<FoldWords>().0);
    let words = list(cx);
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(KEY, &words)
    {
        log::warn!("could not save fold words: {err}");
    }
    cx.refresh_windows();
}

/// Demo mode: `"fold_words": ["word", ...]`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(words) = app.get("fold_words").and_then(|v| v.as_array()) else { return };
    cx.set_global(FoldWords(words.iter().filter_map(|w| w.as_str().map(str::to_lowercase)).collect()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_comments_not_stories() {
        let words = vec!["crypto".to_string()];
        let comment = |text: &str| Item { id: 2, kind: hn_api::ItemKind::Comment, parent: Some(1), text: Some(text.into()), ..Item::default() };
        assert_eq!(find(&comment("Is this <i>Crypto</i> again?"), &words), Some("crypto".into()));
        assert_eq!(find(&comment("cryptography is fine"), &words), None);
        let story = Item { id: 3, title: Some("Crypto news".into()), ..Item::default() };
        assert_eq!(find(&story, &words), None);
        let (new, old) = (Item { time: 50, ..comment("crypto again") }, Item { time: 5, ..comment("crypto then") });
        let all = [new, old, story, comment("rust")];
        assert_eq!(would_fold(&["crypto".into(), "rust".into(), "zig".into()], all.iter(), 10), [1, 0, 0]);
    }
}

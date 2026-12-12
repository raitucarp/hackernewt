//! Highlights: passages saved from a comment or a story's article, each
//! with an optional note, listed on the Highlights page newest first.
//! Kept in the cache's settings.

use gpui_kit::{App, BorrowAppContext as _, Global};
use hn_api::ItemId;
use serde::{Deserialize, Serialize};

use super::AppState;

const KEY: &str = "highlights";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Highlight {
    /// Unique among highlights: when it was made, in milliseconds.
    pub id: u64,
    /// The comment or story the passage is from.
    pub item: ItemId,
    /// Who wrote it (for an article: the site).
    pub by: String,
    /// The story's title.
    pub title: String,
    pub quote: String,
    #[serde(default)]
    pub note: String,
    pub added: i64,
    /// From the story's article, not a comment.
    #[serde(default)]
    pub article: bool,
    /// Your tags, lowercase, in the order given.
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Default)]
struct Highlights(Vec<Highlight>);

impl Global for Highlights {}

pub fn init(cx: &mut App) {
    let list: Vec<Highlight> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(Highlights(list));
}

/// Every highlight, newest first.
pub fn list(cx: &App) -> &[Highlight] {
    cx.try_global::<Highlights>().map_or(&[], |h| &h.0)
}

fn change(cx: &mut App, f: impl FnOnce(&mut Vec<Highlight>)) {
    cx.update_global::<Highlights, _>(|h, _| f(&mut h.0));
    cx.refresh_windows();
    super::highlights_folder::changed(cx);
    if crate::demo::get(cx).is_some() {
        return;
    }
    if let Err(err) = AppState::hub(cx).store().set_setting(KEY, &list(cx).to_vec()) {
        log::warn!("could not save highlights: {err}");
    }
}

/// Save a passage; says what happened.
pub fn add(item: ItemId, by: &str, title: &str, quote: &str, note: &str, article: bool, cx: &mut App) -> String {
    let id = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    let highlight = Highlight {
        id,
        item,
        by: by.to_string(),
        title: title.to_string(),
        quote: quote.trim().to_string(),
        note: note.trim().to_string(),
        added: hn_cache::now(),
        article,
        tags: Vec::new(),
    };
    change(cx, |all| all.insert(0, highlight));
    "Highlight saved. See it on the Highlights page.".to_string()
}

/// Take one away; what comes back (and where) puts it back.
pub fn remove(id: u64, cx: &mut App) -> Option<(usize, Highlight)> {
    let at = list(cx).iter().position(|h| h.id == id)?;
    let gone = list(cx)[at].clone();
    change(cx, |all| drop(all.remove(at)));
    Some((at, gone))
}

pub fn restore((at, highlight): (usize, Highlight), cx: &mut App) {
    change(cx, |all| all.insert(at.min(all.len()), highlight));
}

pub fn set_note(id: u64, note: &str, cx: &mut App) {
    change(cx, |all| all.iter_mut().filter(|h| h.id == id).for_each(|h| h.note = note.trim().to_string()));
}

pub fn set_tags(id: u64, text: &str, cx: &mut App) {
    let tags = parse_tags(text);
    change(cx, |all| all.iter_mut().filter(|h| h.id == id).for_each(|h| h.tags = tags.clone()));
}

/// Tags as typed: split at commas (or `#`), trimmed, lowercased, each once.
pub fn parse_tags(text: &str) -> Vec<String> {
    let mut tags: Vec<String> = Vec::new();
    for tag in text.split([',', '#']).map(|t| t.trim().to_lowercase()).filter(|t| !t.is_empty()) {
        if !tags.contains(&tag) {
            tags.push(tag);
        }
    }
    tags
}

/// Every tag in `all` with how many passages have it, most used first.
pub fn tag_counts(all: &[Highlight]) -> Vec<(String, usize)> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for tag in all.iter().flat_map(|h| &h.tags) {
        match counts.iter_mut().find(|(t, _)| t == tag) {
            Some((_, n)) => *n += 1,
            None => counts.push((tag.clone(), 1)),
        }
    }
    counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    counts
}

/// The sentences of `text`, for picking a passage: split after `.`, `!`
/// or `?` followed by a space, and at line breaks.
pub fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let mut start = 0;
        let chars: Vec<(usize, char)> = line.char_indices().collect();
        for (i, &(at, c)) in chars.iter().enumerate() {
            let next_space = chars.get(i + 1).is_some_and(|(_, n)| n.is_whitespace());
            if matches!(c, '.' | '!' | '?') && next_space {
                out.push(line[start..at + c.len_utf8()].trim().to_string());
                start = at + c.len_utf8();
            }
        }
        let rest = line[start..].trim();
        if !rest.is_empty() {
            out.push(rest.to_string());
        }
    }
    out
}

/// Demo mode: `"highlights": [Highlight, "added" as seconds ago]`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(mut all) = app.get("highlights").and_then(|v| serde_json::from_value::<Vec<Highlight>>(v.clone()).ok()) else { return };
    all.iter_mut().for_each(|h| h.added = hn_cache::now() - h.added);
    cx.set_global(Highlights(all));
    if let Some(folder) = app.get("highlights_folder").and_then(|v| v.as_str()) {
        super::highlights_folder::set(Some(folder.to_string()), cx, |_, _| {});
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_tags, sentences};

    #[test]
    fn splits_into_sentences() {
        assert_eq!(parse_tags(" Design, sqlite,#Ideas, design ,"), ["design", "sqlite", "ideas"]);
        assert_eq!(sentences("One. Two? Three!\nA list item\n\nv1.2 is out. Done"), ["One.", "Two?", "Three!", "A list item", "v1.2 is out.", "Done"]);
    }
}

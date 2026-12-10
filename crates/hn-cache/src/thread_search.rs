//! Full-text search over the threads you've read, offline: every comment
//! kept in the cache under some stories, matched against words (all of
//! them, ignoring case), for searching History.

use std::collections::HashMap;

use hn_api::{Item, ItemId};
use redb::{ReadableDatabase, ReadableTable};

use crate::entry::Stamped;
use crate::store::CacheStore;
use crate::tables::ITEMS;

/// A comment that matched: its id, who wrote it, and a piece of its text
/// around the first word.
#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub id: ItemId,
    pub by: String,
    pub excerpt: String,
}

/// Comments listed at most for each story.
const PER_STORY: usize = 3;
/// Characters shown around the word.
const AROUND: usize = 70;

/// HN's comment HTML as plain text: paragraphs as spaces, tags dropped,
/// the few entities it uses decoded.
pub fn plain(html: &str) -> String {
    let html = html.replace("<p>", " ");
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    let decoded = out.replace("&#x27;", "'").replace("&quot;", "\"").replace("&#x2F;", "/").replace("&gt;", ">").replace("&lt;", "<").replace("&amp;", "&");
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A piece of `text` around `at` (a byte offset), with … where cut.
fn excerpt(text: &str, at: usize) -> String {
    let mut start = at.saturating_sub(AROUND);
    while !text.is_char_boundary(start) {
        start -= 1;
    }
    let mut end = (at + AROUND).min(text.len());
    while !text.is_char_boundary(end) {
        end += 1;
    }
    format!("{}{}{}", if start > 0 { "…" } else { "" }, text[start..end].trim(), if end < text.len() { "…" } else { "" })
}

/// Whether `item` holds every one of `words` (lowercase); its hit if so.
fn hit(item: &Item, words: &[String]) -> Option<Hit> {
    let text = plain(item.text.as_deref()?);
    let lower = text.to_lowercase();
    if !words.iter().all(|w| lower.contains(w.as_str())) {
        return None;
    }
    // Lowercasing can move byte offsets in a few scripts; fall back to the start.
    let at = lower.find(words[0].as_str()).filter(|at| text.is_char_boundary(*at)).unwrap_or(0);
    Some(Hit { id: item.id, by: item.by.clone().unwrap_or_default(), excerpt: excerpt(&text, at) })
}

impl CacheStore {
    /// The comments under each of `stories` that hold all of `words`
    /// (lowercase), in reading order, a few per story. Stories with none
    /// are left out; a cache that can't be read finds nothing.
    pub fn search_threads(&self, stories: &[ItemId], words: &[String]) -> HashMap<ItemId, Vec<Hit>> {
        let mut found = HashMap::new();
        if words.is_empty() {
            return found;
        }
        let Ok(tx) = self.db().begin_read() else { return found };
        let Ok(table) = tx.open_table(ITEMS) else { return found };
        let get = |id: ItemId| -> Option<Item> { serde_json::from_slice::<Stamped<Item>>(table.get(id).ok()??.value()).ok().map(|s| s.value) };
        for &story in stories {
            let Some(root) = get(story) else { continue };
            let (mut hits, mut stack): (Vec<Hit>, Vec<ItemId>) = (Vec::new(), root.kids.iter().rev().copied().collect());
            while let Some(id) = stack.pop() {
                let Some(item) = get(id) else { continue };
                stack.extend(item.kids.iter().rev());
                if !item.deleted && !item.dead {
                    hits.extend(hit(&item, words));
                }
                if hits.len() >= PER_STORY {
                    break;
                }
            }
            if !hits.is_empty() {
                found.insert(story, hits);
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_from_comment_html() {
        assert_eq!(plain("Don&#x27;t<p>use <i>this</i> &amp; that"), "Don't use this & that");
    }

    #[test]
    fn finds_comments_holding_every_word() {
        let dir = tempfile::tempdir().unwrap();
        let store = CacheStore::open(&dir.path().join("t.redb")).unwrap();
        let story = Item { id: 1, title: Some("Notes".into()), kids: vec![2, 3], ..Default::default() };
        let a =
            Item { id: 2, by: Some("ana".into()), text: Some("I keep my notes in <i>SQLite</i>, synced by hand.".into()), kids: vec![4], parent: Some(1), ..Default::default() };
        let b = Item { id: 3, by: Some("bo".into()), text: Some("Plain files win.".into()), parent: Some(1), ..Default::default() };
        let c = Item { id: 4, by: Some("cy".into()), text: Some("SQLite is synced how?".into()), parent: Some(2), ..Default::default() };
        store.put_items(&[story, a, b, c]).unwrap();
        let found = store.search_threads(&[1, 99], &["sqlite".into(), "synced".into()]);
        let ids: Vec<ItemId> = found[&1].iter().map(|h| h.id).collect();
        assert_eq!(ids, [2, 4]);
        assert_eq!(found[&1][0].excerpt, "I keep my notes in SQLite, synced by hand.");
        assert!(!found.contains_key(&99));
    }
}

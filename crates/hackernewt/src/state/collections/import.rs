//! Import bookmarks from a file: HackerNewt's own exports (Markdown, JSON
//! or CSV, see `csv`), a `collections.json`, or any text with Hacker News
//! links in it.
//! Markdown headings (`## Name`) name collections; anything else goes to
//! Saved. Posts already saved stay as they are.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use hn_api::ItemId;
use serde::Deserialize;

use super::model::{Bookmark, Library};

/// What a file holds: collections by name, each newest first, and notes.
#[derive(Debug, Default, PartialEq)]
pub struct Found {
    pub sections: Vec<(String, Vec<Bookmark>)>,
    pub notes: BTreeMap<ItemId, String>,
    pub tags: BTreeMap<ItemId, Vec<String>>,
}

/// A collection in an exported JSON file.
#[derive(Deserialize)]
struct Exported {
    name: String,
    #[serde(default)]
    items: Vec<ExportedItem>,
}

#[derive(Deserialize)]
struct ExportedItem {
    id: ItemId,
    #[serde(default)]
    title: String,
    #[serde(default)]
    by: String,
    note: Option<String>,
}

/// Read `text`; `now` dates the bookmarks, the first listed newest.
pub fn read(text: &str, now: i64) -> Found {
    if let Ok(lib) = serde_json::from_str::<Library>(text) {
        return Found { sections: lib.collections.into_iter().map(|c| (c.name, c.items)).collect(), notes: lib.notes, tags: lib.tags };
    }
    if let Some(found) = super::csv::read(text, now) {
        return found;
    }
    if let Ok(sections) = serde_json::from_str::<Vec<Exported>>(text) {
        let mut found = Found::default();
        for s in sections {
            found.notes.extend(s.items.iter().filter_map(|e| Some((e.id, e.note.clone()?))));
            let marks = s.items.into_iter().enumerate().map(|(i, e)| Bookmark { id: e.id, added: now - i as i64, title: e.title, by: e.by }).collect();
            found.sections.push((s.name, marks));
        }
        return found;
    }
    links(text, now)
}

/// Markdown or plain text: every Hacker News item link, under the last
/// `## heading`; `Note:` and `by name` lines describe the link above.
fn links(text: &str, now: i64) -> Found {
    let (mut found, mut name, mut marks) = (Found::default(), "Saved".to_string(), Vec::<Bookmark>::new());
    for line in text.lines().map(str::trim) {
        if let Some(heading) = line.strip_prefix("## ") {
            if !marks.is_empty() {
                found.sections.push((std::mem::replace(&mut name, heading.trim().to_string()), std::mem::take(&mut marks)));
            } else {
                name = heading.trim().to_string();
            }
            continue;
        }
        if line.starts_with('>') {
            continue;
        }
        if let (Some(note), Some(last)) = (line.strip_prefix("Note:"), marks.last()) {
            found.notes.insert(last.id, note.trim().to_string());
            continue;
        }
        let ids = item_ids(line);
        if let (true, Some(by), Some(last)) = (ids.is_empty(), line.split(" · ").find_map(|part| part.strip_prefix("by ")), marks.last_mut()) {
            last.by = by.trim().to_string();
        }
        for id in ids {
            if !marks.iter().any(|m| m.id == id) {
                let added = now - (found.sections.iter().map(|s| s.1.len()).sum::<usize>() + marks.len()) as i64;
                marks.push(Bookmark { id, added, title: title(line).unwrap_or_default(), by: String::new() });
            }
        }
    }
    if !marks.is_empty() {
        found.sections.push((name, marks));
    }
    found
}

/// The ids in every `item?id=` link on `line`.
fn item_ids(line: &str) -> Vec<ItemId> {
    line.match_indices("item?id=").filter_map(|(at, key)| line[at + key.len()..].split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()).collect()
}

/// A Markdown link's text: `[Title](…)`.
fn title(line: &str) -> Option<String> {
    let start = line.find('[')? + 1;
    let end = start + line[start..].find("](")?;
    Some(line[start..end].replace(r"\[", "[").replace(r"\]", "]").replace(r"\\", r"\"))
}

impl Library {
    /// Add what `found` holds: each collection into the one of that name
    /// (made if missing), and notes and tags where a post has none. Returns how many
    /// bookmarks were new.
    pub fn import(&mut self, found: Found) -> usize {
        let mut added = 0;
        for (name, marks) in found.sections {
            let known = self.collections.iter().find(|c| c.name.eq_ignore_ascii_case(name.trim())).map(|c| c.id.clone());
            let id = known.unwrap_or_else(|| self.create(&name));
            let Some(c) = self.collections.iter_mut().find(|c| c.id == id) else { continue };
            for mark in marks {
                if !c.items.iter().any(|b| b.id == mark.id) {
                    c.items.push(mark);
                    added += 1;
                }
            }
            c.items.sort_by_key(|b| Reverse(b.added));
        }
        for (id, note) in found.notes {
            if self.contains(id) && self.note(id).is_none() {
                self.set_note(id, &note);
            }
        }
        for (id, tags) in found.tags {
            if self.contains(id) && self.tags(id).is_empty() {
                self.set_tags(id, tags);
            }
        }
        added
    }
}

#[cfg(test)]
mod tests;

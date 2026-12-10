//! Bookmarks grouped into named collections, kept as plain JSON the user
//! can read, back up or edit. "Saved" always exists and takes plain
//! bookmarks; an item may sit in several collections. A saved post may
//! carry a note of yours, kept once however many collections hold it.

use std::collections::BTreeMap;

use hn_api::{Item, ItemId};
use serde::{Deserialize, Serialize};

pub const SAVED: &str = "saved";
const VERSION: u32 = 1;

/// One bookmarked item, with enough to show it before it loads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: ItemId,
    /// When it was saved, Unix seconds.
    pub added: i64,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub by: String,
}

impl Bookmark {
    pub fn of(item: &Item, added: i64) -> Self {
        Self { id: item.id, added, title: item.title.clone().unwrap_or_default(), by: item.author().to_string() }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Collection {
    pub id: String,
    pub name: String,
    /// Newest first.
    #[serde(default)]
    pub items: Vec<Bookmark>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Library {
    pub version: u32,
    pub collections: Vec<Collection>,
    /// Your notes on saved posts, by id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub notes: BTreeMap<ItemId, String>,
    /// Your tags on saved posts, by id (see `tags`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tags: BTreeMap<ItemId, Vec<String>>,
}

impl Default for Library {
    fn default() -> Self {
        Self { version: VERSION, collections: vec![Collection { id: SAVED.into(), name: "Saved".into(), items: Vec::new() }], notes: BTreeMap::new(), tags: BTreeMap::new() }
    }
}

impl Library {
    /// Make sure "Saved" exists (a hand-edited file may have dropped it).
    pub fn repaired(mut self) -> Self {
        if self.get(SAVED).is_none() {
            self.collections.insert(0, Library::default().collections.remove(0));
        }
        self
    }

    pub fn get(&self, id: &str) -> Option<&Collection> {
        self.collections.iter().find(|c| c.id == id)
    }

    fn get_mut(&mut self, id: &str) -> Option<&mut Collection> {
        self.collections.iter_mut().find(|c| c.id == id)
    }

    /// Whether `item` is in any collection.
    pub fn contains(&self, item: ItemId) -> bool {
        self.collections.iter().any(|c| c.items.iter().any(|b| b.id == item))
    }

    pub fn holds(&self, collection: &str, item: ItemId) -> bool {
        self.get(collection).is_some_and(|c| c.items.iter().any(|b| b.id == item))
    }

    /// Add to or take out of one collection; `true` when it is now in.
    pub fn toggle(&mut self, collection: &str, bookmark: Bookmark) -> bool {
        let Some(c) = self.get_mut(collection) else { return false };
        match c.items.iter().position(|b| b.id == bookmark.id) {
            Some(ix) => {
                c.items.remove(ix);
                if !self.contains(bookmark.id) {
                    self.drop_extras(bookmark.id);
                }
                false
            }
            None => {
                c.items.insert(0, bookmark);
                true
            }
        }
    }

    /// Take `item` out of every collection.
    pub fn forget(&mut self, item: ItemId) {
        for c in &mut self.collections {
            c.items.retain(|b| b.id != item);
        }
        self.drop_extras(item);
    }

    /// Your note on a saved post.
    pub fn note(&self, item: ItemId) -> Option<&str> {
        self.notes.get(&item).map(String::as_str)
    }

    /// Set the note on a saved post; blank takes it away.
    pub fn set_note(&mut self, item: ItemId, note: &str) {
        match note.trim() {
            "" => self.notes.remove(&item),
            note => self.notes.insert(item, note.to_string()),
        };
    }

    /// A new, empty collection; returns its id.
    pub fn create(&mut self, name: &str) -> String {
        let slug: String = name.trim().to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
        let slug = slug.trim_matches('-');
        let base = if slug.is_empty() { "collection".to_string() } else { slug.to_string() };
        let mut id = base.clone();
        let mut n = 2;
        while self.get(&id).is_some() {
            id = format!("{base}-{n}");
            n += 1;
        }
        self.collections.push(Collection { id: id.clone(), name: name.trim().to_string(), items: Vec::new() });
        id
    }

    pub fn rename(&mut self, collection: &str, name: &str) {
        if let Some(c) = self.get_mut(collection) {
            c.name = name.trim().to_string();
        }
    }

    /// Every bookmark once, newest first.
    pub fn all(&self) -> Vec<Bookmark> {
        let mut out: Vec<Bookmark> = Vec::new();
        for b in self.collections.iter().flat_map(|c| c.items.iter()) {
            match out.iter_mut().find(|o| o.id == b.id) {
                Some(seen) => seen.added = seen.added.max(b.added),
                None => out.push(b.clone()),
            }
        }
        out.sort_by_key(|b| std::cmp::Reverse(b.added));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(id: ItemId, added: i64) -> Bookmark {
        Bookmark { id, added, title: String::new(), by: String::new() }
    }

    #[test]
    fn toggling_and_collections() {
        let mut lib = Library::default();
        assert!(lib.toggle(SAVED, mark(1, 10)));
        let reads = lib.create("Good reads!");
        assert_eq!(reads, "good-reads");
        assert_eq!(lib.create("Good reads!"), "good-reads-2");
        assert!(lib.toggle(&reads, mark(1, 20)));
        assert!(lib.toggle(&reads, mark(2, 15)));
        assert_eq!(lib.all().iter().map(|b| b.id).collect::<Vec<_>>(), [1, 2]);
        assert!(!lib.toggle(SAVED, mark(1, 30)));
        assert!(lib.contains(1) && lib.holds(&reads, 1) && !lib.holds(SAVED, 1));
        lib.set_note(2, "  read on the train ");
        assert_eq!(lib.note(2), Some("read on the train"));
        lib.forget(1);
        assert!(!lib.contains(1));
        assert!(!lib.toggle(&reads, mark(2, 0)) && lib.note(2).is_none());
        assert!(lib.delete_keeping(SAVED).is_none());
        assert!(lib.delete_keeping(&reads).is_some_and(|gone| gone.moved() == 0));
        assert!(lib.get(SAVED).is_some() && lib.get(&reads).is_none());
    }

    #[test]
    fn hand_edited_files_get_saved_back() {
        let lib: Library = serde_json::from_str(r#"{"version":1,"collections":[{"id":"x","name":"X"}]}"#).unwrap();
        let lib = lib.repaired();
        assert_eq!(lib.collections[0].id, SAVED);
        assert_eq!(lib.collections.len(), 2);
    }
}

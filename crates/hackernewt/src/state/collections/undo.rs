//! Taking a post out of every collection, and putting it back exactly as it
//! was (same collections, same places, same note) when the removal is undone.
//! Deleting a collection likewise: posts no other collection holds move to
//! Saved, so nothing is lost, and Undo puts the collection back.

use hn_api::ItemId;

use super::model::{Bookmark, Collection, Library, SAVED};

/// Where a post was saved, and its note, from before it was taken out.
#[derive(Debug, Clone, PartialEq)]
pub struct Taken {
    places: Vec<(String, usize, Bookmark)>,
    note: Option<String>,
    tags: Vec<String>,
}

impl Library {
    /// Take `item` out of every collection, keeping what it takes to undo.
    pub fn take(&mut self, item: ItemId) -> Taken {
        let places = self.collections.iter().filter_map(|c| c.items.iter().position(|b| b.id == item).map(|ix| (c.id.clone(), ix, c.items[ix].clone()))).collect();
        let taken = Taken { places, note: self.note(item).map(str::to_string), tags: self.tags(item).to_vec() };
        self.forget(item);
        taken
    }

    /// Undo [`Self::take`]: back where it was, in collections that still exist.
    pub fn put_back(&mut self, taken: Taken) {
        let mut id = None;
        for (collection, ix, bookmark) in taken.places {
            id = Some(bookmark.id);
            if let Some(c) = self.collections.iter_mut().find(|c| c.id == collection && !c.items.iter().any(|b| b.id == bookmark.id)) {
                c.items.insert(ix.min(c.items.len()), bookmark);
            }
        }
        if let (Some(id), Some(note)) = (id, taken.note) {
            self.notes.entry(id).or_insert(note);
        }
        if let Some(id) = id.filter(|_| !taken.tags.is_empty()) {
            self.tags.entry(id).or_insert(taken.tags);
        }
    }
}

/// A deleted collection, where it stood, and which of its posts went to
/// Saved because nothing else held them.
#[derive(Debug, Clone, PartialEq)]
pub struct Deleted {
    at: usize,
    collection: Collection,
    moved: Vec<ItemId>,
}

impl Deleted {
    pub fn name(&self) -> &str {
        &self.collection.name
    }

    /// How many posts moved to Saved.
    pub fn moved(&self) -> usize {
        self.moved.len()
    }
}

impl Library {
    /// Delete a collection ("Saved" stays), moving posts only it held to Saved.
    pub fn delete_keeping(&mut self, collection: &str) -> Option<Deleted> {
        if collection == SAVED {
            return None;
        }
        let at = self.collections.iter().position(|c| c.id == collection)?;
        let gone = self.collections.remove(at);
        let orphans: Vec<Bookmark> = gone.items.iter().filter(|b| !self.contains(b.id)).cloned().collect();
        let moved = orphans.iter().map(|b| b.id).collect();
        if let Some(saved) = self.collections.iter_mut().find(|c| c.id == SAVED) {
            saved.items.extend(orphans);
            saved.items.sort_by_key(|b| std::cmp::Reverse(b.added));
        }
        Some(Deleted { at, collection: gone, moved })
    }

    /// Undo [`Self::delete_keeping`].
    pub fn restore(&mut self, deleted: Deleted) {
        if let Some(saved) = self.collections.iter_mut().find(|c| c.id == SAVED) {
            saved.items.retain(|b| !deleted.moved.contains(&b.id));
        }
        if !self.collections.iter().any(|c| c.id == deleted.collection.id) {
            self.collections.insert(deleted.at.min(self.collections.len()), deleted.collection);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn put_back_restores_places_and_note() {
        let mut lib = Library::default();
        let first = lib.create("Reading");
        for (id, c) in [(1, "saved"), (2, "saved"), (1, first.as_str())] {
            lib.toggle(c, Bookmark { id, added: 0, title: format!("#{id}"), by: "pg".into() });
        }
        lib.set_note(1, "keep");
        lib.set_tags(1, vec!["rust".into()]);
        let before = lib.clone();
        let taken = lib.take(1);
        assert!(!lib.contains(1) && lib.note(1).is_none());
        lib.put_back(taken);
        assert_eq!(lib, before);
    }

    #[test]
    fn deleting_keeps_orphans_in_saved_until_undone() {
        let mut lib = Library::default();
        let reads = lib.create("Reading");
        for (id, c) in [(1, "saved"), (1, reads.as_str()), (2, reads.as_str())] {
            lib.toggle(c, Bookmark { id, added: id as i64, title: String::new(), by: String::new() });
        }
        let before = lib.clone();
        let deleted = lib.delete_keeping(&reads).expect("deleted");
        assert_eq!((deleted.name(), deleted.moved()), ("Reading", 1));
        assert!(lib.get(&reads).is_none() && lib.contains(2));
        lib.restore(deleted);
        assert_eq!(lib, before);
        assert!(lib.delete_keeping(SAVED).is_none());
    }
}

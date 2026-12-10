//! Changes to many saved posts at once, from the Saved page's select mode:
//! moving them to one collection, keeping when each was saved, its note
//! and its tags.

use hn_api::ItemId;

use super::model::{Bookmark, Library};

impl Library {
    /// Move `items` into collection `to`: out of collection `from`, or out
    /// of every other collection when `from` is `None`. Returns how many
    /// were moved; posts already only in `to` don't count.
    pub fn move_to(&mut self, items: &[ItemId], from: Option<&str>, to: &str) -> usize {
        if self.get(to).is_none() || from == Some(to) {
            return 0;
        }
        let mut moved = 0;
        for &id in items {
            let Some(mark) = self.collections.iter().flat_map(|c| c.items.iter()).find(|b| b.id == id).cloned() else { continue };
            let mut changed = false;
            for c in self.collections.iter_mut().filter(|c| c.id != to && from.is_none_or(|f| f == c.id)) {
                let before = c.items.len();
                c.items.retain(|b| b.id != id);
                changed |= c.items.len() != before;
            }
            if !self.holds(to, id) {
                insert_by_age(self.collections.iter_mut().find(|c| c.id == to).map(|c| &mut c.items), mark);
                changed = true;
            }
            moved += usize::from(changed);
        }
        moved
    }
}

/// Put `mark` among `items` (newest first) where its save time belongs.
fn insert_by_age(items: Option<&mut Vec<Bookmark>>, mark: Bookmark) {
    let Some(items) = items else { return };
    let at = items.iter().position(|b| b.added < mark.added).unwrap_or(items.len());
    items.insert(at, mark);
}

#[cfg(test)]
mod tests {
    use super::super::model::SAVED;
    use super::*;

    #[test]
    fn moving_keeps_notes_tags_and_order() {
        let mut lib = Library::default();
        let reads = lib.create("Reading");
        for id in [1, 2, 3] {
            lib.toggle(SAVED, Bookmark { id, added: id as i64 * 10, title: String::new(), by: String::new() });
        }
        lib.toggle(&reads, Bookmark { id: 4, added: 25, title: String::new(), by: String::new() });
        lib.set_note(1, "keep");
        lib.set_tags(1, vec!["rust".into()]);
        assert_eq!(lib.move_to(&[1, 3], Some(SAVED), &reads), 2);
        let order: Vec<ItemId> = lib.get(&reads).map(|c| c.items.iter().map(|b| b.id).collect()).unwrap_or_default();
        assert_eq!(order, [3, 4, 1]);
        assert!(!lib.holds(SAVED, 1) && lib.note(1) == Some("keep") && lib.tags(1) == ["rust"]);
        lib.toggle(SAVED, Bookmark { id: 4, added: 25, title: String::new(), by: String::new() });
        assert_eq!(lib.move_to(&[4], None, SAVED), 1);
        assert!(lib.holds(SAVED, 4) && !lib.holds(&reads, 4));
        assert_eq!(lib.move_to(&[2], Some(SAVED), SAVED), 0);
        assert_eq!(lib.move_to(&[2], None, SAVED), 0);
    }
}

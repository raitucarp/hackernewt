//! The order of a collection, which you can change: Read later is a queue,
//! and listening to it follows this order (see `state::listen`). Also
//! putting a whole collection in an order, and tidying bookmarks out.

use hn_api::ItemId;

use super::model::{Bookmark, Library};

/// Where to move a bookmark within its collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Top,
    Up,
    Down,
    Bottom,
}

impl Library {
    /// Move `item` within `collection`; false when it isn't there or is
    /// already at that end.
    pub fn place(&mut self, collection: &str, item: ItemId, to: Place) -> bool {
        let Some(c) = self.collections.iter_mut().find(|c| c.id == collection) else { return false };
        let Some(at) = c.items.iter().position(|b| b.id == item) else { return false };
        let last = c.items.len() - 1;
        let target = match to {
            Place::Top => 0,
            Place::Up => at.saturating_sub(1),
            Place::Down => (at + 1).min(last),
            Place::Bottom => last,
        };
        if target == at {
            return false;
        }
        let mark = c.items.remove(at);
        c.items.insert(target, mark);
        true
    }

    /// Put `collection` in the order of `ids`; any not named keep their
    /// order after them. False when nothing moved.
    pub fn arrange(&mut self, collection: &str, ids: &[ItemId]) -> bool {
        let Some(c) = self.collections.iter_mut().find(|c| c.id == collection) else { return false };
        let before: Vec<ItemId> = c.items.iter().map(|b| b.id).collect();
        c.items.sort_by_key(|b| ids.iter().position(|id| *id == b.id).unwrap_or(usize::MAX));
        c.items.iter().map(|b| b.id).ne(before)
    }

    /// Take the bookmarks `pick` chooses out of `collection`; how many went.
    pub fn take_out(&mut self, collection: &str, pick: impl Fn(&Bookmark) -> bool) -> usize {
        let marks: Vec<Bookmark> = self.get(collection).map(|c| c.items.iter().filter(|b| pick(b)).cloned().collect()).unwrap_or_default();
        for mark in &marks {
            self.toggle(collection, mark.clone());
        }
        marks.len()
    }
}

#[cfg(test)]
mod tests {
    use super::super::model::SAVED;
    use super::*;

    #[test]
    fn bookmarks_move_within_their_collection() {
        let mut lib = Library::default();
        for id in [3, 2, 1] {
            lib.toggle(SAVED, Bookmark { id, added: id as i64, title: String::new(), by: String::new() });
        }
        let order = |lib: &Library| lib.get(SAVED).unwrap().items.iter().map(|b| b.id).collect::<Vec<_>>();
        assert_eq!(order(&lib), [1, 2, 3]);
        assert!(lib.place(SAVED, 3, Place::Top));
        assert_eq!(order(&lib), [3, 1, 2]);
        assert!(lib.place(SAVED, 1, Place::Down));
        assert_eq!(order(&lib), [3, 2, 1]);
        assert!(!lib.place(SAVED, 1, Place::Down) && !lib.place(SAVED, 3, Place::Up) && !lib.place(SAVED, 9, Place::Top));
        assert!(lib.place(SAVED, 3, Place::Bottom) && lib.place(SAVED, 1, Place::Up));
        assert_eq!(order(&lib), [1, 2, 3]);
        assert!(lib.arrange(SAVED, &[2, 3]) && order(&lib) == [2, 3, 1]);
        assert!(!lib.arrange(SAVED, &[2, 3]));
        assert_eq!(lib.take_out(SAVED, |b| b.id != 3), 2);
        assert_eq!(order(&lib), [3]);
    }
}

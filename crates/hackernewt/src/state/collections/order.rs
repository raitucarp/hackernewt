//! The order of a collection, which you can change: Read later is a queue,
//! and listening to it follows this order (see `state::listen`).

use hn_api::ItemId;

use super::model::Library;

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
}

#[cfg(test)]
mod tests {
    use super::super::model::{Bookmark, SAVED};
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
    }
}

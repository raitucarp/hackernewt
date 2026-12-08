//! The stories you watch, newest watch first, with how many comments each
//! had when you last read it and when HackerNewt last told you about it.

use hn_api::ItemId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Watched {
    pub id: ItemId,
    /// When you started watching (Unix seconds).
    pub since: i64,
    /// Comments the story had when you last opened it, or started watching.
    pub seen: i64,
    /// Comments the story had when HackerNewt last noticed new ones.
    pub told: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct List {
    #[serde(default)]
    pub stories: Vec<Watched>,
}

impl List {
    pub fn get(&self, id: ItemId) -> Option<&Watched> {
        self.stories.iter().find(|w| w.id == id)
    }

    pub fn contains(&self, id: ItemId) -> bool {
        self.get(id).is_some()
    }

    pub fn ids(&self) -> Vec<ItemId> {
        self.stories.iter().map(|w| w.id).collect()
    }

    /// Start watching `id` (it has `comments` now), or stop. Returns
    /// whether it is watched afterwards.
    pub fn toggle(&mut self, id: ItemId, comments: i64, now: i64) -> bool {
        if let Some(at) = self.stories.iter().position(|w| w.id == id) {
            self.stories.remove(at);
            return false;
        }
        self.stories.insert(0, Watched { id, since: now, seen: comments, told: comments });
        true
    }

    /// You opened `id` with `comments` showing: all of them are read.
    /// Returns whether anything changed.
    pub fn saw(&mut self, id: ItemId, comments: i64) -> bool {
        let Some(w) = self.stories.iter_mut().find(|w| w.id == id) else { return false };
        let before = *w;
        w.seen = comments;
        w.told = w.told.max(comments);
        *w != before
    }

    /// Fresh comment counts for some stories: returns each watched one
    /// that gained comments since last noticed, with how many, and notes
    /// the new counts. A count that fell (comments deleted) lowers both
    /// marks, so comments posted after it still count as new.
    pub fn observe(&mut self, fresh: &[(ItemId, i64)]) -> Vec<(ItemId, i64)> {
        let mut news = Vec::new();
        for &(id, comments) in fresh {
            let Some(w) = self.stories.iter_mut().find(|w| w.id == id) else { continue };
            if comments > w.told {
                news.push((id, comments - w.told));
            }
            w.told = comments;
            w.seen = w.seen.min(comments);
        }
        news
    }

    /// Comments on `id` you haven't read, given it has `comments` now.
    pub fn unseen(&self, id: ItemId, comments: i64) -> i64 {
        self.get(id).map_or(0, |w| (comments - w.seen).max(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggling_adds_on_top_and_removes() {
        let mut list = List::default();
        assert!(list.toggle(1, 10, 100));
        assert!(list.toggle(2, 0, 200));
        assert_eq!(list.ids(), [2, 1]);
        assert!(!list.toggle(1, 12, 300));
        assert_eq!(list.ids(), [2]);
    }

    #[test]
    fn new_comments_are_told_once_and_unseen_until_read() {
        let mut list = List::default();
        list.toggle(1, 10, 100);
        assert_eq!(list.observe(&[(1, 10), (9, 50)]), []);
        assert_eq!(list.observe(&[(1, 14)]), [(1, 4)]);
        assert_eq!(list.observe(&[(1, 14)]), []);
        assert_eq!(list.unseen(1, 14), 4);
        assert!(list.saw(1, 14));
        assert_eq!(list.unseen(1, 14), 0);
        assert!(!list.saw(1, 14));
    }

    #[test]
    fn deleted_comments_lower_the_mark() {
        let mut list = List::default();
        list.toggle(1, 10, 100);
        assert_eq!(list.observe(&[(1, 8)]), []);
        assert_eq!(list.observe(&[(1, 9)]), [(1, 1)]);
        assert_eq!(list.unseen(1, 9), 1);
    }
}

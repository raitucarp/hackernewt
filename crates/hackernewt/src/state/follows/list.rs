//! The people you follow, and for each one how far you've read and how far
//! you've been told. Plain data, so it is easy to test.

use hn_api::ItemId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Followed {
    pub name: String,
    /// When you followed them, Unix seconds.
    pub since: i64,
    /// Their newest post you had when you last opened the Following page.
    /// Anything newer is new to you. 0 until their profile first loads.
    #[serde(default)]
    pub seen: ItemId,
    /// Their newest post a notification has covered.
    #[serde(default)]
    pub alerted: ItemId,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct List {
    /// Most recently followed first.
    pub people: Vec<Followed>,
}

impl List {
    pub fn contains(&self, name: &str) -> bool {
        self.people.iter().any(|f| f.name == name)
    }

    /// Follow `name`, or stop; returns whether they are followed now.
    pub fn toggle(&mut self, name: &str, now: i64) -> bool {
        if let Some(at) = self.people.iter().position(|f| f.name == name) {
            self.people.remove(at);
            return false;
        }
        self.people.insert(0, Followed { name: name.to_string(), since: now, seen: 0, alerted: 0 });
        true
    }

    pub fn names(&self) -> Vec<String> {
        self.people.iter().map(|f| f.name.clone()).collect()
    }

    /// Take in `name`'s posts (`submitted`, newest first) and return the ones
    /// no notification has covered yet. The first time, their existing posts
    /// become the starting point and nothing is returned; `skip` of them
    /// (the demo's choice) are left counted as new.
    pub fn observe(&mut self, name: &str, submitted: &[ItemId], skip: usize) -> Vec<ItemId> {
        let Some(person) = self.people.iter_mut().find(|f| f.name == name) else { return Vec::new() };
        let Some(&newest) = submitted.iter().max() else { return Vec::new() };
        if person.seen == 0 {
            let mut ids = submitted.to_vec();
            ids.sort_unstable_by(|a, b| b.cmp(a));
            person.seen = ids.get(skip).copied().unwrap_or(1);
            person.alerted = newest;
            return Vec::new();
        }
        let news: Vec<ItemId> = submitted.iter().copied().filter(|id| *id > person.alerted).collect();
        person.alerted = person.alerted.max(newest);
        news
    }

    /// `name`'s posts in `submitted` newer than what you last saw.
    pub fn unseen(&self, name: &str, submitted: &[ItemId]) -> Vec<ItemId> {
        match self.people.iter().find(|f| f.name == name) {
            Some(person) if person.seen != 0 => submitted.iter().copied().filter(|id| *id > person.seen).collect(),
            _ => Vec::new(),
        }
    }

    /// You've now seen everything up to `newest` from `name`. Returns
    /// whether anything changed.
    pub fn mark_seen(&mut self, name: &str, newest: ItemId) -> bool {
        match self.people.iter_mut().find(|f| f.name == name) {
            Some(person) if newest > person.seen => {
                person.seen = newest;
                person.alerted = person.alerted.max(newest);
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggling_keeps_newest_first() {
        let mut list = List::default();
        assert!(list.toggle("ann", 1));
        assert!(list.toggle("bo", 2));
        assert_eq!(list.names(), ["bo", "ann"]);
        assert!(!list.toggle("ann", 3));
        assert_eq!(list.names(), ["bo"]);
        assert!(list.contains("bo") && !list.contains("ann"));
    }

    #[test]
    fn first_look_sets_the_start_then_only_newer_posts_count() {
        let mut list = List::default();
        list.toggle("ann", 1);
        assert!(list.observe("ann", &[30, 20, 10], 0).is_empty());
        assert!(list.unseen("ann", &[30, 20, 10]).is_empty());
        assert_eq!(list.observe("ann", &[50, 40, 30, 20], 0), [50, 40]);
        assert!(list.observe("ann", &[50, 40, 30, 20], 0).is_empty(), "told once");
        assert_eq!(list.unseen("ann", &[50, 40, 30, 20]), [50, 40]);
        assert!(list.mark_seen("ann", 50));
        assert!(list.unseen("ann", &[50, 40, 30]).is_empty());
        assert!(!list.mark_seen("ann", 40));
    }

    #[test]
    fn skip_leaves_the_newest_counted_as_new() {
        let mut list = List::default();
        list.toggle("ann", 1);
        list.observe("ann", &[30, 20, 10], 2);
        assert_eq!(list.unseen("ann", &[30, 20, 10]), [30, 20]);
        assert!(list.observe("ann", &[30, 20, 10], 2).is_empty(), "no alert for the start");
    }

    #[test]
    fn old_files_without_marks_still_load() {
        let list: List = serde_json::from_str(r#"{"people":[{"name":"ann","since":5}]}"#).unwrap();
        assert_eq!(list.people[0].seen, 0);
    }
}

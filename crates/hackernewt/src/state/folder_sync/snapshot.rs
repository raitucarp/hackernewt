//! What one computer shares through the sync folder, and how another
//! computer's share is added to yours. Adding only: something removed on
//! one computer stays on the others.

use std::collections::BTreeMap;

use gpui_kit::App;
use hn_api::ItemId;
use hn_cache::ReadMark;
use serde::{Deserialize, Serialize};

use crate::state::collections::{self, Bookmark};
use crate::state::custom_feeds::{self, Feed};
use crate::state::{follows, reading, saved_searches};

/// Read stories shared at most, latest first.
const READS: usize = 500;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub device: String,
    /// When it was written, Unix seconds.
    #[serde(default)]
    pub at: i64,
    /// Collection id, its name, and its bookmarks.
    #[serde(default)]
    pub collections: Vec<(String, String, Vec<Bookmark>)>,
    #[serde(default)]
    pub notes: BTreeMap<ItemId, String>,
    #[serde(default)]
    pub tags: BTreeMap<ItemId, Vec<String>>,
    #[serde(default)]
    pub follows: Vec<String>,
    #[serde(default)]
    pub searches: Vec<String>,
    #[serde(default)]
    pub feeds: Vec<Feed>,
    #[serde(default)]
    pub reads: Vec<(ItemId, ReadMark)>,
}

/// This computer's share now (`at` left 0, so equal shares compare equal).
pub fn take(device: &str, cx: &App) -> Snapshot {
    let lib = collections::library(cx);
    Snapshot {
        device: device.to_string(),
        at: 0,
        collections: lib.collections.iter().map(|c| (c.id.clone(), c.name.clone(), c.items.clone())).collect(),
        notes: lib.notes.clone(),
        tags: lib.tags.clone(),
        follows: follows::list(cx).people.iter().map(|f| f.name.clone()).collect(),
        searches: saved_searches::list(cx).into_iter().map(|s| s.text).collect(),
        feeds: custom_feeds::list(cx).to_vec(),
        reads: reading::history(cx).into_iter().take(READS).collect(),
    }
}

/// How many things `other` added here.
pub fn add(other: &Snapshot, cx: &mut App) -> usize {
    let mut added = collections::update(cx, |lib| {
        let mut n = 0;
        for (id, name, marks) in &other.collections {
            let id = match lib.get(id).or_else(|| lib.collections.iter().find(|c| c.name == *name)) {
                Some(c) => c.id.clone(),
                None => lib.create(name),
            };
            // Oldest first, as each is put on top.
            let missing: Vec<Bookmark> = marks.iter().rev().filter(|m| !lib.holds(&id, m.id)).cloned().collect();
            for mark in missing {
                lib.toggle(&id, mark);
                n += 1;
            }
        }
        for (item, note) in &other.notes {
            if lib.contains(*item) && lib.note(*item).is_none() {
                lib.set_note(*item, note);
                n += 1;
            }
        }
        let tagged: Vec<(ItemId, Vec<String>)> =
            other.tags.iter().filter(|(id, _)| lib.contains(**id)).map(|(id, tags)| (*id, tags.iter().filter(|t| !lib.tags(*id).contains(t)).cloned().collect())).collect();
        for (item, new) in tagged {
            n += new.len();
            lib.add_tags(item, &new);
        }
        n
    });
    let people: Vec<&String> = other.follows.iter().filter(|n| !follows::follows(n, cx)).collect();
    for name in people {
        follows::toggle(name, cx);
        added += 1;
    }
    let searches: Vec<&String> = other.searches.iter().filter(|t| !saved_searches::is_pinned(t, cx)).collect();
    for text in searches {
        saved_searches::toggle(text, cx);
        added += 1;
    }
    for feed in &other.feeds {
        let have = custom_feeds::list(cx).iter().any(|f| f.name == feed.name && f.base == feed.base && f.words == feed.words);
        if !have {
            custom_feeds::create(&feed.name, feed.base, feed.words.clone(), feed.min_points, cx);
            added += 1;
        }
    }
    for &(id, mark) in &other.reads {
        if reading::mark(id, cx).is_none_or(|m| m.at < mark.at) {
            reading::set(id, Some(mark), cx);
            added += 1;
        }
    }
    added
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_or_partial_file_still_reads() {
        let old: Snapshot = serde_json::from_str(r#"{ "device": "laptop", "follows": ["pg"] }"#).expect("snapshot");
        assert_eq!((old.device.as_str(), old.follows.len(), old.collections.len()), ("laptop", 1, 0));
    }
}

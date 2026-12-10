//! Your tags on saved posts: short labels such as `rust` or `to-try`, kept
//! once per post however many collections hold it, as notes are. A post
//! taken out of every collection loses its tags with its note.

use std::collections::BTreeMap;

use hn_api::ItemId;

use super::model::Library;

/// `text` as a tag: trimmed, lowercased, a leading `#` dropped and spaces
/// as dashes; `None` when nothing is left.
pub fn clean(text: &str) -> Option<String> {
    let tag: String = text.trim().trim_start_matches('#').trim().to_lowercase().split_whitespace().collect::<Vec<_>>().join("-");
    (!tag.is_empty()).then(|| tag.chars().take(32).collect())
}

/// The tags in `text`, split on commas, each once, in the order typed.
pub fn parse(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for tag in text.split(',').filter_map(clean) {
        if !out.contains(&tag) {
            out.push(tag);
        }
    }
    out
}

impl Library {
    /// Your tags on a saved post, in the order you gave them.
    pub fn tags(&self, item: ItemId) -> &[String] {
        self.tags.get(&item).map_or(&[], Vec::as_slice)
    }

    /// Replace the tags on a saved post; none takes them away.
    pub fn set_tags(&mut self, item: ItemId, tags: Vec<String>) {
        match tags.is_empty() {
            true => self.tags.remove(&item),
            false => self.tags.insert(item, tags),
        };
    }

    /// Add `tags` to those a saved post has.
    pub fn add_tags(&mut self, item: ItemId, tags: &[String]) {
        let mut have = self.tags(item).to_vec();
        have.extend(tags.iter().filter(|t| !self.tags(item).contains(t)).cloned());
        self.set_tags(item, have);
    }

    /// Every tag on a post still saved, with how many posts carry it: the
    /// most used first, then by name.
    pub fn all_tags(&self) -> Vec<(String, usize)> {
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for tag in self.tags.iter().filter(|(id, _)| self.contains(**id)).flat_map(|(_, tags)| tags) {
            *counts.entry(tag).or_default() += 1;
        }
        let mut out: Vec<(String, usize)> = counts.into_iter().map(|(t, n)| (t.to_string(), n)).collect();
        out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        out
    }

    /// Forget what you added to a post that is no longer saved anywhere.
    pub(super) fn drop_extras(&mut self, item: ItemId) {
        self.notes.remove(&item);
        self.tags.remove(&item);
    }
}

#[cfg(test)]
mod tests {
    use super::super::model::{Bookmark, SAVED};
    use super::*;

    #[test]
    fn tags_are_cleaned_and_counted() {
        assert_eq!(clean("  #Local First "), Some("local-first".into()));
        assert_eq!(clean(" # "), None);
        assert_eq!(parse("rust, Rust, to try,,"), ["rust", "to-try"]);
        let mut lib = Library::default();
        for id in [1, 2, 3] {
            lib.toggle(SAVED, Bookmark { id, added: id as i64, title: String::new(), by: String::new() });
        }
        lib.set_tags(1, parse("rust, sync"));
        lib.set_tags(2, parse("sync"));
        lib.add_tags(2, &parse("sync, rust"));
        lib.set_tags(3, parse("zig"));
        assert_eq!(lib.tags(2), ["sync", "rust"]);
        assert_eq!(lib.all_tags(), [("rust".into(), 2), ("sync".into(), 2), ("zig".into(), 1)]);
        lib.forget(3);
        assert!(lib.tags(3).is_empty() && lib.all_tags().len() == 2);
        lib.set_tags(1, Vec::new());
        assert!(lib.tags(1).is_empty());
    }
}

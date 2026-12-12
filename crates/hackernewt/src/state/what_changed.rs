//! What changed in a thread since your last visit, by conversation: how
//! many of the new comments are new top-level replies, and how many came
//! under each older top-level reply, by who wrote it. "3 under @brannoch,
//! 2 new top-level replies". Counts the comments loaded so far.

use hn_api::{Item, ItemId};

use super::ItemStore;

/// The most conversations named; the rest are summed.
const NAMED: usize = 3;

#[derive(Debug, Default, PartialEq)]
pub struct Changed {
    /// New top-level replies.
    pub top: usize,
    /// New comments under each top-level reply (its author), most first.
    pub under: Vec<(String, usize)>,
}

impl Changed {
    pub fn total(&self) -> usize {
        self.top + self.under.iter().map(|(_, n)| n).sum::<usize>()
    }
}

/// The comments under `story` posted after `since`, as far as loaded.
pub fn of(store: &ItemStore, story: &Item, since: i64) -> Changed {
    let mut changed = Changed::default();
    for kid in story.kids.iter().filter_map(|id| store.get(*id)) {
        if kid.time > since && kid.is_visible() {
            changed.top += 1;
        }
        let n = newer(store, &kid.kids, since, 0);
        if n > 0 {
            match changed.under.iter_mut().find(|(who, _)| who == kid.author()) {
                Some((_, m)) => *m += n,
                None => changed.under.push((kid.author().to_string(), n)),
            }
        }
    }
    changed.under.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    changed
}

/// New comments among `ids` and their replies.
fn newer(store: &ItemStore, ids: &[ItemId], since: i64, depth: usize) -> usize {
    if depth > 200 {
        return 0;
    }
    ids.iter().filter_map(|id| store.get(*id)).map(|c| usize::from(c.time > since && c.is_visible()) + newer(store, &c.kids, since, depth + 1)).sum()
}

/// "3 under @brannoch, 2 under your comment, 2 new top-level replies, 1
/// elsewhere".
pub fn line(changed: &Changed, me: Option<&str>) -> String {
    let mut parts: Vec<String> = changed
        .under
        .iter()
        .take(NAMED)
        .map(|(who, n)| {
            if Some(who.as_str()) == me {
                format!("{n} under your comment")
            } else {
                format!("{n} under @{who}")
            }
        })
        .collect();
    if changed.top > 0 {
        parts.push(format!("{} new top-level {}", changed.top, crate::util::format::noun(changed.top, "reply", "replies")));
    }
    let rest: usize = changed.under.iter().skip(NAMED).map(|(_, n)| n).sum();
    if rest > 0 {
        parts.push(format!("{rest} elsewhere"));
    }
    parts.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn post(id: ItemId, parent: ItemId, by: &str, time: i64, kids: &[ItemId]) -> Item {
        Item { id, kind: hn_api::ItemKind::Comment, parent: Some(parent), by: Some(by.into()), time, kids: kids.to_vec(), text: Some("x".into()), ..Item::default() }
    }

    #[test]
    fn groups_new_comments_by_conversation() {
        let mut store = ItemStore::default();
        store.insert_for_test([
            post(2, 1, "ann", 10, &[3, 4]),
            post(3, 2, "bo", 50, &[5]),
            post(4, 2, "cy", 60, &[]),
            post(5, 3, "ann", 70, &[]),
            post(6, 1, "me", 20, &[7]),
            post(7, 6, "dee", 80, &[]),
            post(8, 1, "eve", 90, &[]),
        ]);
        let story = Item { id: 1, kids: vec![2, 6, 8], ..Item::default() };
        let changed = of(&store, &story, 40);
        assert_eq!(changed, Changed { top: 1, under: vec![("ann".into(), 3), ("me".into(), 1)] });
        assert_eq!(changed.total(), 5);
        assert_eq!(line(&changed, Some("me")), "3 under @ann, 1 under your comment, 1 new top-level reply");
    }
}

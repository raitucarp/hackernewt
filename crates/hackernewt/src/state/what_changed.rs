//! What changed in a thread since your last visit, by conversation: how
//! many of the new comments are new top-level replies, and how many came
//! under each older top-level reply, by who wrote it. "3 under @brannoch,
//! 2 new top-level replies". Counts the comments loaded so far. Each
//! named part keeps the reply it leads to, so the thread can jump there.

use hn_api::{Item, ItemId};

use super::ItemStore;

/// The most conversations named; the rest are summed.
const NAMED: usize = 3;

#[derive(Debug, Default, PartialEq)]
pub struct Changed {
    /// New top-level replies.
    pub top: usize,
    /// The first new top-level reply.
    pub first_top: Option<ItemId>,
    /// New comments under each top-level reply's author: how many, and
    /// the first of that author's replies they came under; most first.
    pub under: Vec<(String, usize, ItemId)>,
}

impl Changed {
    pub fn total(&self) -> usize {
        self.top + self.under.iter().map(|(_, n, _)| n).sum::<usize>()
    }
}

/// The comments under `story` posted after `since`, as far as loaded.
pub fn of(store: &ItemStore, story: &Item, since: i64) -> Changed {
    let mut changed = Changed::default();
    for kid in story.kids.iter().filter_map(|id| store.get(*id)) {
        if kid.time > since && kid.is_visible() {
            changed.top += 1;
            changed.first_top.get_or_insert(kid.id);
        }
        let n = newer(store, &kid.kids, since, 0);
        if n > 0 {
            match changed.under.iter_mut().find(|(who, _, _)| who == kid.author()) {
                Some((_, m, _)) => *m += n,
                None => changed.under.push((kid.author().to_string(), n, kid.id)),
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
#[cfg(test)]
fn line(changed: &Changed, me: Option<&str>) -> String {
    parts(changed, me).into_iter().map(|(text, _)| text).collect::<Vec<_>>().join(", ")
}

/// The line's parts, each with the top-level reply it leads to.
pub fn parts(changed: &Changed, me: Option<&str>) -> Vec<(String, Option<ItemId>)> {
    let named = |(who, n, at): &(String, usize, ItemId)| match Some(who.as_str()) == me {
        true => (format!("{n} under your comment"), Some(*at)),
        false => (format!("{n} under @{who}"), Some(*at)),
    };
    let mut parts: Vec<(String, Option<ItemId>)> = changed.under.iter().take(NAMED).map(named).collect();
    if changed.top > 0 {
        parts.push((format!("{} new top-level {}", changed.top, crate::util::format::noun(changed.top, "reply", "replies")), changed.first_top));
    }
    let rest: usize = changed.under.iter().skip(NAMED).map(|(_, n, _)| n).sum();
    if rest > 0 {
        parts.push((format!("{rest} elsewhere"), None));
    }
    parts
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
        assert_eq!(changed, Changed { top: 1, first_top: Some(8), under: vec![("ann".into(), 3, 2), ("me".into(), 1, 6)] });
        assert_eq!(changed.total(), 5);
        assert_eq!(line(&changed, Some("me")), "3 under @ann, 1 under your comment, 1 new top-level reply");
    }
}

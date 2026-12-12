//! Reply chains, Twitter style: a top comment, its first reply and that
//! reply's first reply, drawn flat in one card and joined by a thread line.
//! Bodies are never clamped, so every card is as tall as its text.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, div, px};
use hn_api::{Item, ItemId};

use crate::state::ItemStore;
use crate::theme::{Palette, gradient};
use crate::ui::masonry::{Key, Tile};
use crate::ui::post::{Density, PostCard};
use crate::util::html_cache;

/// Replies looked at per level, to step over deleted or dead ones.
const LOOKAHEAD: usize = 2;

/// `top` followed by its first visible reply, and so on, `depth` long.
pub fn build(store: &ItemStore, top: Item, depth: usize) -> Vec<Item> {
    let mut chain = vec![top];
    while chain.len() < depth {
        let tail = chain.last().expect("chain starts non-empty");
        match store.many(&tail.kids).into_iter().take(LOOKAHEAD).find(Item::is_visible) {
            Some(next) => chain.push(next),
            None => break,
        }
    }
    chain
}

/// Ids still needed for `chain` to reach full depth.
pub fn frontier(chain: &[Item], depth: usize) -> Vec<ItemId> {
    match chain.last() {
        Some(tail) if chain.len() < depth => tail.kids.iter().take(LOOKAHEAD).copied().collect(),
        _ => Vec::new(),
    }
}

/// The story's first `count` visible top comments, each grown into a
/// reply chain `depth` long.
pub fn chains(store: &ItemStore, story: &Item, count: usize, depth: usize) -> Vec<Vec<Item>> {
    store.many(&story.kids[..story.kids.len().min(count + 2)]).into_iter().filter(Item::is_visible).take(count).map(|top| build(store, top, depth)).collect()
}

/// Rough rendered height, for masonry placement.
pub fn weight(chain: &[Item]) -> usize {
    chain.iter().map(|c| c.text.as_deref().map(|t| html_cache::prepared(t).weight).unwrap_or(1) + 2).sum()
}

/// `chain` as a masonry tile, keyed by its first post.
pub fn tile(chain: Vec<Item>, p: &Palette) -> Tile {
    let key = Key::Item(chain.first().map_or(0, |c| c.id));
    Tile::new(key, weight(&chain), card(chain, None, None, p))
}

/// `chain` in one card; replies posted after `since` are marked **New**,
/// and those by `op`, the story's poster, **OP**.
pub fn card(chain: Vec<Item>, since: Option<i64>, op: Option<&str>, p: &Palette) -> AnyElement {
    div().flex().flex_col().rounded(px(16.)).border_1().border_color(p.border).bg(gradient::panel(p, 160.)).overflow_hidden().children(posts(chain, since, op)).into_any_element()
}

/// `chain`'s posts, unframed, one under the other at the same left edge and
/// joined by the thread line: for laying out flat inside another card.
pub fn posts(chain: Vec<Item>, since: Option<i64>, op: Option<&str>) -> Vec<AnyElement> {
    let last = chain.len().saturating_sub(1);
    chain
        .into_iter()
        .enumerate()
        .map(|(ix, item)| {
            let (fresh, seen) = (since.is_some_and(|since| item.time > since), since.is_some_and(|since| item.time <= since));
            let mine = op.is_some() && item.by.as_deref() == op;
            PostCard::new("chain", item).density(Density::Compact).full_text().no_divider().connector(ix < last).follows(ix > 0).fresh(fresh).seen(seen).op(mine).into_any_element()
        })
        .collect()
}

/// Most replies one card lists when every reply is shown.
pub const EVERY_CAP: usize = 120;

/// Walks `root`'s replies depth first, as the thread reads: `keep` gets each
/// id, loaded or not, and says whether to go on under it.
fn walk(store: &ItemStore, root: &Item, mut keep: impl FnMut(ItemId, Option<&Item>) -> bool) {
    let mut stack: Vec<ItemId> = root.kids.iter().rev().copied().collect();
    while let Some(id) = stack.pop() {
        let item = store.get(id);
        if keep(id, item)
            && let Some(item) = item
        {
            stack.extend(item.kids.iter().rev().copied());
        }
    }
}

/// Every visible reply under `root`, in reading order, at most [`EVERY_CAP`].
pub fn every(store: &ItemStore, root: &Item) -> Vec<Item> {
    let mut out = Vec::new();
    walk(store, root, |_, item| match item {
        Some(item) if item.is_visible() && out.len() < EVERY_CAP => {
            out.push(item.clone());
            true
        }
        _ => false,
    });
    out
}

/// The ids [`every`] shows or still needs to load.
pub fn every_ids(store: &ItemStore, root: &Item) -> Vec<ItemId> {
    let mut ids = Vec::new();
    walk(store, root, |id, item| {
        let more = ids.len() < EVERY_CAP * 2;
        if more {
            ids.push(id);
        }
        more && item.is_some_and(Item::is_visible)
    });
    ids
}

/// [`every`]'s replies in one flat column: the thread line joins a reply to
/// the one it answers right above it; any other says whom it is replying to.
pub fn every_posts(replies: Vec<Item>, root: (ItemId, String), since: Option<i64>, op: Option<&str>) -> Vec<AnyElement> {
    let mut authors: std::collections::HashMap<ItemId, String> = replies.iter().map(|r| (r.id, r.author().to_string())).collect();
    authors.insert(root.0, root.1);
    let ids: Vec<(ItemId, Option<ItemId>)> = replies.iter().map(|r| (r.id, r.parent)).collect();
    replies
        .into_iter()
        .enumerate()
        .map(|(ix, item)| {
            let above = if ix == 0 { root.0 } else { ids[ix - 1].0 };
            let under_above = item.parent == Some(above);
            let joins = ids.get(ix + 1).is_some_and(|next| next.1 == Some(item.id));
            let to = (!under_above).then(|| item.parent.and_then(|p| authors.get(&p).cloned())).flatten();
            let (fresh, seen) = (since.is_some_and(|since| item.time > since), since.is_some_and(|since| item.time <= since));
            let mine = op.is_some() && item.by.as_deref() == op;
            let card = PostCard::new("every", item).density(Density::Compact).full_text().no_divider().connector(joins).follows(ix > 0 && under_above);
            card.reply_to(to).fresh(fresh).seen(seen).op(mine).into_any_element()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use hn_api::Item;

    use crate::state::ItemStore;

    #[test]
    fn every_reply_reads_depth_first_and_skips_the_dead() {
        let at = |id, parent, kids: Vec<u64>| Item { id, parent: Some(parent), kids, text: Some("x".into()), by: Some("a".into()), ..Item::default() };
        let dead = Item { dead: true, ..at(5, 1, vec![6]) };
        let store = ItemStore::of([at(2, 1, vec![3]), at(3, 2, vec![]), at(4, 1, vec![]), dead, at(6, 5, vec![])]);
        let root = Item { id: 1, kids: vec![2, 4, 5, 7], ..Item::default() };
        let ids: Vec<u64> = super::every(&store, &root).iter().map(|i| i.id).collect();
        assert_eq!(ids, [2, 3, 4]);
        assert_eq!(super::every_ids(&store, &root), [2, 3, 4, 5, 7]);
    }
}

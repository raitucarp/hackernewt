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

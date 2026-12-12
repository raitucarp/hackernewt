//! Conversation tiles for every masonry outside the feed (threads, profiles,
//! Domain, Saved), drawn the way the feed draws a story: the post, then up
//! to [`BRANCHES`] of its replies under it, each grown one reply per level
//! into an X-style reply chain joined by a thread line, or, with every
//! reply on (thread pages), the whole conversation in reading order. Replies sit flat in
//! the post's own card, at its left edge, with no indent or inner frame.

use std::collections::HashSet;

use gpui_kit::prelude::*;
use gpui_kit::{App, div, px};
use hn_api::{Item, ItemId};

use super::reply_chain;
use crate::state::{AppState, ItemStore, prefs};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::masonry::{Key, Tile};
use crate::ui::post::{Density, PostCard};
use crate::util::html_cache;

/// Most replies shown under a post; deeper levels show one each.
pub const BRANCHES: usize = 3;

/// How a conversation is cut: replies under the post, and chain length.
#[derive(Clone, Copy)]
pub struct Shape {
    pub branches: usize,
    pub depth: usize,
    /// Your last visit (Unix seconds): posts after it are marked **New**.
    pub since: Option<i64>,
    /// Every reply under the post, flat, instead of the chains.
    pub every: bool,
}

impl Shape {
    /// From the comment settings, never more than [`BRANCHES`] replies.
    pub fn from_prefs(cx: &App) -> Self {
        let prefs = prefs::get(cx);
        Self { branches: prefs.comments_per_story.min(BRANCHES), depth: prefs.chain_depth, since: None, every: false }
    }
}

/// Ids the conversation under `root` shows or still needs.
pub fn wanted(store: &ItemStore, root: &Item, shape: Shape) -> Vec<ItemId> {
    if shape.branches == 0 {
        return Vec::new();
    }
    if shape.every {
        return reply_chain::every_ids(store, root);
    }
    let mut ids: Vec<ItemId> = root.kids.iter().take(shape.branches + 2).copied().collect();
    for chain in reply_chain::chains(store, root, shape.branches, shape.depth) {
        ids.extend(chain.iter().map(|c| c.id));
        ids.extend(reply_chain::frontier(&chain, shape.depth));
    }
    ids
}

/// Ask the store for `roots` and the conversations under them; returns
/// every id involved, for the view to watch.
pub fn ensure(roots: &[ItemId], cx: &mut App) -> HashSet<ItemId> {
    let shape = Shape::from_prefs(cx);
    let store = AppState::items(cx);
    let read = store.read(cx);
    let mut ids: Vec<ItemId> = roots.to_vec();
    for root in read.many(roots) {
        ids.extend(wanted(read, &root, shape));
    }
    let watched = ids.iter().copied().collect();
    store.update(cx, |store, cx| store.ensure(ids, cx));
    watched
}

/// Rough height of `item`'s own card, in lines.
fn own_estimate(item: &Item) -> usize {
    let body = item.text.as_deref().map(|t| html_cache::prepared(t).weight).unwrap_or(0);
    body + if item.is_comment() { 3 } else { 5 + if item.url.is_some() { 11 } else { 0 } }
}

/// `root` with its replies under it, as one framed masonry tile.
pub fn tile(scope: &str, store: &ItemStore, root: Item, shape: Shape, p: &Palette) -> Tile {
    tile_marked(scope, store, root, shape, false, p)
}

/// [`tile`], marked **New** when `fresh` or posted since `shape.since`,
/// with an accent edge.
pub fn tile_marked(scope: &str, store: &ItemStore, root: Item, shape: Shape, fresh: bool, p: &Palette) -> Tile {
    let fresh = fresh || shape.since.is_some_and(|since| root.time > since);
    let seen = !fresh && root.is_comment() && shape.since.is_some_and(|since| root.time <= since);
    let branches = match (shape.branches, shape.every) {
        (0, _) => Vec::new(),
        (_, true) => Some(reply_chain::every(store, &root)).filter(|all| !all.is_empty()).into_iter().collect(),
        _ => reply_chain::chains(store, &root, shape.branches, shape.depth),
    };
    let estimate = own_estimate(&root) + branches.iter().map(|c| reply_chain::weight(c) + 1).sum::<usize>();
    let (key, total) = (Key::Item(root.id), root.descendants.max(root.kids.len() as i64));
    let compact = root.is_comment();
    // Replies by whoever posted the story get an OP tag; the story itself doesn't need one.
    let op = if compact { store.poster(root.id) } else { root.by.clone() };
    // Story cards pad 16px, compact replies 12px: line their avatars up.
    let edge = if compact { 0. } else { 4. };
    let mine = compact && op.as_deref() == root.by.as_deref();
    let poster = (root.id, root.author().to_string());
    let card = PostCard::new(scope, root).density(if compact { Density::Compact } else { Density::Feed }).full_text().no_divider().fresh(fresh).seen(seen).op(mine);
    let replies = (!branches.is_empty()).then(|| {
        let label = if total == 1 { "1 reply".to_string() } else { format!("{total} replies") };
        let head = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(12.))
            .pt(px(8.))
            .text_xs()
            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
            .text_color(p.muted)
            .child(glyph(AppIcon::Thread, 13., p.ember))
            .child(label);
        let chains = branches.into_iter().enumerate().map(|(ix, chain)| {
            let posts = if shape.every {
                reply_chain::every_posts(chain, poster.clone(), shape.since, op.as_deref())
            } else {
                reply_chain::posts(chain, shape.since, op.as_deref())
            };
            div().flex().flex_col().when(ix > 0, |el| el.border_t_1().border_color(p.hairline)).children(posts)
        });
        div().flex().flex_col().px(px(edge)).pb(px(4.)).border_t_1().border_color(p.hairline).child(head).children(chains)
    });
    let element = div()
        .flex()
        .flex_col()
        .rounded(px(16.))
        .border_1()
        .border_color(if fresh { gradient::with_alpha(p.ember, 0.55) } else { p.border })
        .bg(gradient::panel(p, 160.))
        .overflow_hidden()
        .child(card)
        .children(replies);
    Tile::new(key, estimate, element)
}

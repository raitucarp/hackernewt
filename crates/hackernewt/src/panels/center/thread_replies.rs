//! A thread's direct replies as one continuous masonry, like the feed: each
//! reply becomes a conversation card (the reply, up to three replies under
//! it, one per level below that; see `cards`) in the shortest column.
//! Replies are revealed a page at a time as the reader nears the end, so
//! columns never restart (no gaps between blocks) and long threads only lay
//! out what has been reached.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};
use std::collections::BTreeSet;

use hn_api::ItemId;

use super::cards::{self, Shape};
use super::thread::ThreadView;
use crate::state::{AppState, ItemStore, muted_chains, prefs};
use crate::theme::Palette;
use crate::ui::masonry::{Heights, Key, Tile, fit, masonry, top};
use crate::ui::skeleton::PostSkeleton;

/// Replies revealed per step; divisible by 2, 3 and 4 columns.
pub const PAGE: usize = 24;
/// Placeholder height of a reply that has not arrived yet.
const PENDING_WEIGHT: usize = 4;

/// How many replies to show after one more step.
pub fn next_shown(shown: usize, total: usize) -> usize {
    (shown + PAGE).min(total)
}

/// What the masonry shows right now.
pub struct RepliesState {
    /// Items loaded in the chains; a change means a new height.
    pub loaded: usize,
    /// Every id shown or still needed.
    pub ids: Vec<ItemId>,
}

pub fn state(store: &ItemStore, kids: &[ItemId], shape: Shape) -> RepliesState {
    let mut state = RepliesState { loaded: 0, ids: Vec::with_capacity(kids.len() * shape.depth) };
    for &id in kids {
        state.ids.push(id);
        let Some(reply) = store.get(id) else { continue };
        state.loaded += 1;
        if !reply.is_visible() {
            continue;
        }
        let under = cards::wanted(store, reply, shape);
        state.loaded += under.iter().filter(|id| store.get(**id).is_some()).count();
        state.ids.extend(under);
    }
    state
}

/// One tile per reply in `kids`, or a placeholder while it loads; a muted
/// conversation in `folded` shows without its replies.
fn tiles(store: &ItemStore, kids: &[ItemId], shape: Shape, folded: &BTreeSet<ItemId>, p: &Palette) -> Vec<Tile> {
    kids.iter()
        .filter_map(|&id| match store.get(id) {
            Some(reply) if reply.is_visible() => {
                let shape = if folded.contains(&id) { Shape { branches: 0, ..shape } } else { shape };
                Some(cards::tile("reply", store, reply.clone(), shape, p))
            }
            Some(_) => None,
            None => Some(Tile::new(Key::Pending(id), PENDING_WEIGHT, PostSkeleton::new(2))),
        })
        .collect()
}

/// The masonry, with the card picked by the keyboard outlined (drawn over
/// it, so nothing moves).
fn render(tiles: Vec<Tile>, columns: usize, heights: &Heights, complete: bool, picked: Option<ItemId>, p: &Palette) -> AnyElement {
    let tiles = tiles
        .into_iter()
        .map(|tile| match picked {
            Some(id) if tile.key == Key::Item(id) => {
                let ring = div().absolute().top_0().left_0().size_full().rounded(px(16.)).border_2().border_color(p.ember);
                Tile { element: div().relative().child(tile.element).child(ring).into_any_element(), ..tile }
            }
            _ => tile,
        })
        .collect();
    div().px(px(12.)).pb(px(10.)).child(masonry(columns, 10., heights, tiles, complete)).into_any_element()
}

/// The row under the masonry while replies remain; reaching it loads more.
fn more(remaining: usize, p: &Palette) -> AnyElement {
    div()
        .flex()
        .justify_center()
        .py(px(14.))
        .text_sm()
        .text_color(p.muted)
        .child(format!("Loading {} more {}…", remaining.min(PAGE), if remaining == 1 { "reply" } else { "replies" }))
        .into_any_element()
}

impl ThreadView {
    pub(super) fn replies_row(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = *Palette::get(cx);
        let kids = self.kids(cx);
        let end = self.shown.min(kids.len());
        let shape = self.reply_shape(cx);
        let columns = fit(prefs::get(cx).columns, self.width.get() - 24., 10.);
        let store = AppState::items(cx);
        // What is shown, and the next page's replies ahead of time.
        let mut wanted = state(store.read(cx), &kids[..end], shape).ids;
        wanted.extend(kids.iter().skip(end).take(PAGE));
        store.update(cx, |store, cx| store.ensure(wanted, cx));
        let tiles = tiles(store.read(cx), &kids[..end], shape, &muted_chains::folded(cx), &p);
        render(tiles, columns, &self.heights, end == kids.len(), self.picked, &p)
    }

    /// How far into the replies row the card for `id` starts.
    pub(super) fn reply_top(&self, id: ItemId, cx: &Context<Self>) -> Option<f32> {
        let kids = self.kids(cx);
        let end = self.shown.min(kids.len());
        let shape = self.reply_shape(cx);
        let columns = fit(prefs::get(cx).columns, self.width.get() - 24., 10.);
        let tiles = tiles(AppState::items(cx).read(cx), &kids[..end], shape, &muted_chains::folded(cx), Palette::get(cx));
        let ix = tiles.iter().position(|t| t.key == Key::Item(id))?;
        let keys: Vec<(Key, usize)> = tiles.iter().map(|t| (t.key, t.estimate)).collect();
        Some(top(columns, 10., &self.heights, &keys, end == kids.len(), ix))
    }

    pub(super) fn more_row(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = *Palette::get(cx);
        let total = self.item(self.id, cx).map(|i| i.kids.len()).unwrap_or_default();
        // Reveal after this frame: rows cannot change mid-layout.
        cx.spawn(async move |this, cx| {
            let _ = this.update(cx, |this, cx| {
                let next = next_shown(this.shown, total);
                if next > this.shown {
                    this.shown = next;
                    this.sync(None, cx);
                }
            });
        })
        .detach();
        more(total.saturating_sub(self.shown), &p)
    }
}

#[cfg(test)]
mod tests {
    use super::{PAGE, next_shown};

    #[test]
    fn pages_stop_at_the_last_reply() {
        assert_eq!(next_shown(0, 100), PAGE);
        assert_eq!(next_shown(PAGE, 30), 30);
        assert_eq!(next_shown(30, 30), 30);
    }
}

//! A thread's direct replies as one continuous masonry, like the feed: each
//! reply grows into a reply chain card and drops into the shortest column.
//! Replies are revealed a page at a time as the reader nears the end, so
//! columns never restart (no gaps between blocks) and long threads only lay
//! out what has been reached.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};
use hn_api::ItemId;

use super::reply_chain;
use super::thread::ThreadView;
use crate::state::{AppState, ItemStore, prefs};
use crate::theme::Palette;
use crate::ui::masonry::{Heights, Key, Tile, fit, masonry};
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

pub fn state(store: &ItemStore, kids: &[ItemId], depth: usize) -> RepliesState {
    let mut state = RepliesState { loaded: 0, ids: Vec::with_capacity(kids.len() * depth) };
    for &id in kids {
        state.ids.push(id);
        let Some(reply) = store.get(id) else { continue };
        state.loaded += 1;
        if !reply.is_visible() {
            continue;
        }
        let chain = reply_chain::build(store, reply.clone(), depth);
        state.loaded += chain.len();
        state.ids.extend(chain.iter().skip(1).map(|c| c.id));
        state.ids.extend(reply_chain::frontier(&chain, depth));
    }
    state
}

fn render(store: &ItemStore, kids: &[ItemId], depth: usize, columns: usize, heights: &Heights, complete: bool, p: &Palette) -> AnyElement {
    let tiles: Vec<Tile> = kids
        .iter()
        .filter_map(|&id| match store.get(id) {
            Some(reply) if reply.is_visible() => Some(reply_chain::tile(reply_chain::build(store, reply.clone(), depth), p)),
            Some(_) => None,
            None => Some(Tile::new(Key::Pending(id), PENDING_WEIGHT, PostSkeleton::new(2))),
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
        let Some(item) = self.item(self.id, cx) else { return div().into_any_element() };
        let end = self.shown.min(item.kids.len());
        let depth = prefs::get(cx).chain_depth;
        let columns = fit(prefs::get(cx).columns, self.width.get() - 24., 10.);
        let store = AppState::items(cx);
        // What is shown, and the next page's replies ahead of time.
        let mut wanted = state(store.read(cx), &item.kids[..end], depth).ids;
        wanted.extend(item.kids.iter().skip(end).take(PAGE));
        store.update(cx, |store, cx| store.ensure(wanted, cx));
        render(store.read(cx), &item.kids[..end], depth, columns, &self.heights, end == item.kids.len(), &p)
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

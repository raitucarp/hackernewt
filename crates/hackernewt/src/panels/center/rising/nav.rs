//! Keyboard reading on Rising (see [`crate::panels::center::card_nav`]): j/k move through
//! the ranking (#1, #2, …), Enter opens the story, o its link.

use gpui_kit::prelude::*;
use gpui_kit::{Context, div, px};
use hn_api::Item;

use super::RisingView;
use super::header as rising_header;
use crate::panels::center::card_nav;
use crate::panels::center::cards::{self, Shape};
use crate::state::ItemStore;
use crate::theme::Palette;
use crate::ui::masonry::Tile;

/// Story `item` as a Rising card: its place and gain over the conversation
/// card, ringed when selected.
pub fn tile(view: &RisingView, store: &ItemStore, item: Item, (rank, gain): (usize, Option<i64>), shape: Shape, p: &Palette) -> Tile {
    let id = item.id;
    let Tile { key, estimate, element } = cards::tile("rising", store, item, shape, p);
    let card = div().flex().flex_col().gap(px(6.)).child(rising_header::place(rank, gain, p)).child(element);
    Tile::new(key, estimate + 2, view.nav.ring(id, card, p))
}

impl RisingView {
    /// Move the selection by `delta` places and bring it into view.
    pub fn select(&mut self, delta: isize, cx: &mut Context<Self>) {
        let ids = card_nav::visible(&self.shown, cx);
        if self.nav.select(&ids, delta) {
            cx.notify();
        }
    }

    pub fn open_selected(&mut self, cx: &mut Context<Self>) {
        self.nav.open(cx);
    }

    pub fn open_link(&mut self, cx: &mut Context<Self>) {
        self.nav.open_link(cx);
    }
}

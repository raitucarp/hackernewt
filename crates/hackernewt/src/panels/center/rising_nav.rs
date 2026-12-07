//! Keyboard reading on Rising: j/k move a selection through the ranking
//! (#1, #2, …) and scroll it into view, Enter opens the story, o its link.
//! The cards sit in masonry columns, so each one records where it was
//! painted and the page scrolls to that spot.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{App, Bounds, Context, Pixels, canvas, div, point, px};
use hn_api::{Item, ItemId};

use super::cards::{self, Shape};
use super::rising::RisingView;
use super::rising_header;
use crate::state::{AppState, ItemStore, Route, reading};
use crate::theme::{Palette, gradient};
use crate::ui::masonry::Tile;

/// Space kept above a card scrolled into view.
const MARGIN: f32 = 12.;
/// A card whose top is at least this far above the bottom edge counts as in view.
const SEEN: f32 = 120.;

/// Where each card was last painted, in window coordinates.
#[derive(Clone, Default)]
pub struct Spots(Rc<RefCell<HashMap<ItemId, Bounds<Pixels>>>>);

impl Spots {
    /// An invisible layer over card `id` that records where it is.
    fn probe(&self, id: ItemId) -> impl IntoElement {
        let spots = self.0.clone();
        canvas(
            move |bounds, _, _| {
                spots.borrow_mut().insert(id, bounds);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    fn get(&self, id: ItemId) -> Option<Bounds<Pixels>> {
        self.0.borrow().get(&id).copied()
    }
}

/// Story `item` as a Rising card: its place and gain over the conversation
/// card, ringed when selected.
pub fn tile(view: &RisingView, store: &ItemStore, item: Item, (rank, gain): (usize, Option<i64>), shape: Shape, p: &Palette) -> Tile {
    let (id, selected) = (item.id, view.selected == Some(item.id));
    let Tile { key, estimate, element } = cards::tile("rising", store, item, shape, p);
    let card = div()
        .relative()
        .flex()
        .flex_col()
        .gap(px(6.))
        .when(selected, |el| el.p(px(4.)).rounded(px(20.)).bg(gradient::with_alpha(p.ember, 0.08)).border_1().border_color(gradient::with_alpha(p.ember, 0.55)))
        .child(rising_header::place(rank, gain, p))
        .child(element)
        .child(view.spots.probe(id));
    Tile::new(key, estimate + 2, card)
}

impl RisingView {
    /// Stories on the page, in ranking order.
    fn visible(&self, cx: &App) -> Vec<ItemId> {
        let store = AppState::items(cx).read(cx);
        self.shown.iter().copied().filter(|id| store.get(*id).is_some_and(Item::is_visible)).collect()
    }

    /// Move the selection by `delta` places and bring it into view.
    pub fn select(&mut self, delta: isize, cx: &mut Context<Self>) {
        let ids = self.visible(cx);
        if ids.is_empty() {
            return;
        }
        let next = match self.selected.and_then(|id| ids.iter().position(|i| *i == id)) {
            Some(at) => (at as isize + delta).clamp(0, ids.len() as isize - 1) as usize,
            None => 0,
        };
        self.selected = Some(ids[next]);
        self.reveal(ids[next]);
        cx.notify();
    }

    /// Scroll so card `id` starts near the top, unless its top is already
    /// in view (most cards are taller than the window).
    fn reveal(&self, id: ItemId) {
        let Some(card) = self.spots.get(id) else { return };
        let view = self.scroll.bounds();
        let offset = f32::from(self.scroll.offset().y);
        let top = f32::from(card.top() - view.top()) - offset;
        if top >= -offset && top <= -offset + f32::from(view.size.height) - SEEN {
            return;
        }
        let y = (top - MARGIN).clamp(0., f32::from(self.scroll.max_offset().y));
        self.scroll.set_offset(point(px(0.), px(-y)));
    }

    fn selected_story(&self, cx: &App) -> Option<Item> {
        AppState::items(cx).read(cx).get(self.selected?).cloned()
    }

    pub fn open_selected(&mut self, cx: &mut Context<Self>) {
        if let Some(story) = self.selected_story(cx) {
            AppState::go(Route::Item(story.id), cx);
        }
    }

    /// Open the selected story's link (or its HN page) in the browser.
    pub fn open_link(&mut self, cx: &mut Context<Self>) {
        if let Some(story) = self.selected_story(cx) {
            reading::mark_read(&story, cx);
            crate::util::browser::open(&story.link(), cx);
        }
    }
}

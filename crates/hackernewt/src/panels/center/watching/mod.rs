//! Watching: the stories you watch, as conversation cards, each topped
//! with how many comments you haven't read. Stories with unread comments
//! come first when the page opens, in reading order across the columns;
//! after that cards keep their places while counts change, and only
//! watching or unwatching reorders them.

use std::cmp::Reverse;
use std::collections::HashSet;

use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Render, Subscription, Window, div, px};
use hn_api::ItemId;

use super::card_nav::{self, CardNav};
use super::cards::{self, Shape};
mod header;

use crate::state::batch::{Changed, on_media};
use crate::state::{AppState, prefs, watching};
use crate::theme::Palette;
use crate::ui::masonry::{Heights, Key, Tile, fit, masonry};
use crate::ui::measure::Width;
use crate::ui::skeleton::PostSkeleton;

pub struct WatchingView {
    /// The stories in page order.
    pub(super) shown: Vec<ItemId>,
    /// Every story has loaded: from then on cards keep their places.
    settled: bool,
    /// Stories and replies on the cards, to repaint when they change.
    watched: HashSet<ItemId>,
    pub(super) nav: CardNav,
    width: Width,
    heights: Heights,
    _subs: Vec<Subscription>,
}

/// The watched stories, those with the most unread comments first, the
/// rest newest watch first.
fn order(cx: &App) -> Vec<ItemId> {
    let mut ids: Vec<(usize, ItemId)> = watching::list(cx).ids().into_iter().enumerate().collect();
    ids.sort_by_key(|&(at, id)| (Reverse(watching::unseen(id, cx)), at));
    ids.into_iter().map(|(_, id)| id).collect()
}

impl WatchingView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut subs = Vec::from(on_media(cx));
        subs.push(cx.subscribe(&AppState::items(cx), |this, _, changed: &Changed<ItemId>, cx| {
            if changed.touches(&this.watched) {
                this.settle(cx);
                this.watch(cx);
                cx.notify();
            }
        }));
        subs.push(cx.observe_global::<watching::Watching>(|this, cx| {
            let now: HashSet<ItemId> = watching::list(cx).ids().into_iter().collect();
            if now != this.shown.iter().copied().collect() {
                this.shown = order(cx);
                this.settled = false;
                this.settle(cx);
                this.watch(cx);
            }
            cx.notify();
        }));
        subs.push(cx.observe_global::<prefs::Prefs>(|this, cx| this.watch(cx)));
        let mut this =
            Self { shown: order(cx), settled: false, watched: HashSet::new(), nav: CardNav::default(), width: Width::default(), heights: Heights::new(cx, |_, _| {}), _subs: subs };
        this.settle(cx);
        this.watch(cx);
        this
    }

    /// Until every story has loaded, sort again as counts become known.
    fn settle(&mut self, cx: &mut Context<Self>) {
        if self.settled {
            return;
        }
        self.shown = order(cx);
        let store = AppState::items(cx).read(cx);
        self.settled = self.shown.iter().all(|id| store.get(*id).is_some());
    }

    /// Load the stories and their replies, and watch them.
    fn watch(&mut self, cx: &mut Context<Self>) {
        let mut watched = cards::ensure(&self.shown, cx);
        watched.extend(self.shown.iter().copied());
        self.watched = watched;
    }

    /// Move the selection by `delta` cards and bring it into view.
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

impl Render for WatchingView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let shape = Shape::from_prefs(cx);
        let store = AppState::items(cx).read(cx);
        let tiles: Vec<Tile> = self
            .shown
            .iter()
            .filter_map(|&id| match store.get(id) {
                Some(item) if item.is_visible() => {
                    let unseen = watching::unseen(id, cx);
                    let Tile { key, estimate, element } = cards::tile("watching", store, item.clone(), shape, &p);
                    let card = div().flex().flex_col().gap(px(6.)).child(header::news(unseen, &p)).child(element);
                    Some(Tile::new(key, estimate + 2, self.nav.ring(id, card, &p)))
                }
                Some(_) => None,
                None => Some(Tile::new(Key::Pending(id), 6, PostSkeleton::new(2))),
            })
            .collect();
        let columns = fit(prefs::get(cx).columns, self.width.get() - 24., 10.);
        let empty = self.shown.is_empty();
        let body =
            div().child(header::header(self.shown.len(), watching::fresh_count(cx), crate::state::caught_up::since(cx), &p)).when(empty, |el| el.child(header::empty(&p))).child(
                div().p(px(12.)).relative().child(self.width.probe(cx.weak_entity(), |_, _| {})).when(!empty, |el| el.child(masonry(columns, 10., &self.heights, tiles, false))),
            );
        div()
            .size_full()
            .relative()
            .child(div().id("watching").size_full().overflow_y_scroll().track_scroll(&self.nav.scroll).child(body))
            .child(crate::ui::scrollbar::overlay("watching-scrollbar", &self.nav.scroll))
    }
}

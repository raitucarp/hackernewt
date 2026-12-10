//! A page of stories picked by a rule, as conversation cards: the daily
//! digest and your own feeds. The candidates load once when the page
//! opens; the pick is made again as their items arrive, and once every
//! one has loaded the cards keep their places.

use std::collections::HashSet;

use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Render, Subscription, Task, Window, div, px};
use hn_api::ItemId;

mod header;
mod rss;
mod save;

pub(super) use save::save_button;

use super::card_nav::{self, CardNav};
use super::cards::{self, Shape};
use crate::state::batch::{Changed, on_media};
use crate::state::{AppState, custom_feeds, prefs};
use crate::theme::Palette;
use crate::ui::masonry::{Heights, Key, Tile, fit, masonry};
use crate::ui::measure::Width;
use crate::ui::skeleton::PostSkeleton;

/// Which rule picks the stories.
#[derive(Clone, Debug, PartialEq)]
pub enum Listing {
    Digest,
    /// A feed of your own, by id.
    Custom(String),
}

impl Listing {
    fn candidates(&self, cx: &App) -> std::pin::Pin<Box<dyn std::future::Future<Output = Vec<ItemId>>>> {
        match self {
            Listing::Digest => Box::pin(crate::state::digest::candidates(cx)),
            Listing::Custom(id) => {
                let base = custom_feeds::get(id, cx).map_or(hn_api::StoryList::Top, |f| f.base);
                Box::pin(AppState::hub(cx).list(base))
            }
        }
    }

    fn pick(&self, candidates: &[ItemId], cx: &App) -> Vec<ItemId> {
        let store = AppState::items(cx).read(cx);
        match self {
            Listing::Digest => crate::state::digest::pick(store.many(candidates).iter(), hn_cache::now(), cx),
            Listing::Custom(id) => {
                let Some(feed) = custom_feeds::get(id, cx) else { return Vec::new() };
                let fits = |item: &&hn_api::Item| item.is_visible() && feed.matches(item) && crate::state::filters::shows(item, cx);
                store.many(candidates).iter().filter(fits).map(|item| item.id).collect()
            }
        }
    }
}

pub struct StoriesView {
    pub(super) listing: Listing,
    candidates: Vec<ItemId>,
    pub(super) shown: Vec<ItemId>,
    /// The candidates' ids have arrived.
    pub(super) loaded: bool,
    /// Every candidate has loaded: from then on cards keep their places.
    settled: bool,
    watched: HashSet<ItemId>,
    pub(super) nav: CardNav,
    width: Width,
    heights: Heights,
    _load: Task<()>,
    _subs: Vec<Subscription>,
}

impl StoriesView {
    pub fn new(listing: Listing, cx: &mut Context<Self>) -> Self {
        let ids = listing.candidates(cx);
        let load = cx.spawn(async move |this, cx| {
            let ids = ids.await;
            let _ = this.update(cx, |this, cx| this.arrived(ids, cx));
        });
        let mut subs = Vec::from(on_media(cx));
        subs.push(cx.subscribe(&AppState::items(cx), |this, _, changed: &Changed<ItemId>, cx| {
            if changed.touches(&this.watched) {
                this.settle(cx);
                cx.notify();
            }
        }));
        subs.push(cx.observe_global::<prefs::Prefs>(|this, cx| this.watch(cx)));
        let heights = Heights::new(cx, |_, _| {});
        let (candidates, shown, watched) = (Vec::new(), Vec::new(), HashSet::new());
        Self { listing, candidates, shown, loaded: false, settled: false, watched, nav: CardNav::default(), width: Width::default(), heights, _load: load, _subs: subs }
    }

    fn arrived(&mut self, ids: Vec<ItemId>, cx: &mut Context<Self>) {
        self.candidates = ids;
        self.loaded = true;
        let ids = self.candidates.clone();
        AppState::items(cx).update(cx, |store, cx| store.ensure(ids, cx));
        self.settle(cx);
        cx.notify();
    }

    /// Until every candidate has loaded, pick again as they arrive.
    fn settle(&mut self, cx: &mut Context<Self>) {
        if !self.settled {
            self.shown = self.listing.pick(&self.candidates, cx);
            let store = AppState::items(cx).read(cx);
            self.settled = self.loaded && self.candidates.iter().all(|id| store.get(*id).is_some());
        }
        self.watch(cx);
    }

    /// Load the shown stories' replies, and watch them and the candidates.
    fn watch(&mut self, cx: &mut Context<Self>) {
        let mut watched = cards::ensure(&self.shown, cx);
        watched.extend(self.candidates.iter().copied());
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

impl Render for StoriesView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let shape = Shape::from_prefs(cx);
        let store = AppState::items(cx).read(cx);
        let tiles: Vec<Tile> = self
            .shown
            .iter()
            .filter_map(|&id| match store.get(id) {
                Some(item) if item.is_visible() => {
                    let Tile { key, estimate, element } = cards::tile("stories", store, item.clone(), shape, &p);
                    Some(Tile::new(key, estimate, self.nav.ring(id, div().child(element), &p)))
                }
                Some(_) => None,
                None => Some(Tile::new(Key::Pending(id), 6, PostSkeleton::new(2))),
            })
            .collect();
        let columns = fit(prefs::get(cx).columns, self.width.get() - 24., 10.);
        let empty = self.loaded && self.settled && tiles.is_empty();
        let body = div()
            .child(header::header(self, &p, cx))
            .when(!self.loaded, |el| el.children((0..4).map(|_| PostSkeleton::new(2))))
            .when(empty, |el| el.child(header::empty(&self.listing, &p)))
            .child(
                div()
                    .p(px(12.))
                    .relative()
                    .child(self.width.probe(cx.weak_entity(), |_, _| {}))
                    .when(!tiles.is_empty(), |el| el.child(masonry(columns, 10., &self.heights, tiles, false))),
            );
        div()
            .size_full()
            .relative()
            .child(div().id("stories").size_full().overflow_y_scroll().track_scroll(&self.nav.scroll).child(body))
            .child(crate::ui::scrollbar::overlay("stories-scrollbar", &self.nav.scroll))
    }
}

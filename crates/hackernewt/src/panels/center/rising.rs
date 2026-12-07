//! Rising: the stories that gained the most points in the last hour, from
//! the score history HackerNewt keeps (see [`crate::ui::trend`]). Only
//! gains it actually saw count, never the guess before it first saw a
//! story. The list is re-read every couple of minutes; a new order waits
//! behind a "Rankings updated" pill so cards never move under the reader.

use std::cmp::Reverse;
use std::collections::HashSet;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Render, ScrollHandle, Subscription, Task, Window, div, px};
use hn_api::ItemId;

use super::cards::{self, Shape};
use super::rising_header;
use super::rising_nav::{self, Spots};
use crate::state::batch::{Changed, on_media};
use crate::state::{AppState, prefs};
use crate::theme::Palette;
use crate::ui::masonry::{Heights, Key, Tile, fit, masonry};
use crate::ui::measure::Width;
use crate::ui::skeleton::PostSkeleton;
use crate::ui::trend::{self, HOUR};

/// Stories shown at most.
pub const LIMIT: usize = 30;
/// Stories whose score moved lately, read from the cache to rank.
const CANDIDATES: usize = 400;
/// How often the candidates are read again.
const EVERY: Duration = Duration::from_secs(120);

pub struct RisingView {
    candidates: Vec<ItemId>,
    /// The ranking on screen, highest gain first.
    pub(super) shown: Vec<ItemId>,
    /// A newer ranking, waiting behind the pill.
    pub(super) pending: Option<Vec<ItemId>>,
    /// Whether the cache has been read once.
    pub(super) scanned: bool,
    /// Every candidate has loaded (or the cache was read twice): from then
    /// on a new order waits behind the pill instead of replacing the page.
    settled: bool,
    watched: HashSet<ItemId>,
    /// The keyboard selection (j/k), by id so a new ranking keeps it.
    pub(super) selected: Option<ItemId>,
    pub(super) scroll: ScrollHandle,
    pub(super) spots: Spots,
    width: Width,
    heights: Heights,
    _scan: Task<()>,
    _subs: Vec<Subscription>,
}

/// `candidates` that gained points in the last hour, most first.
pub fn rank(candidates: &[ItemId], cx: &App) -> Vec<ItemId> {
    let now = hn_cache::now();
    let store = AppState::items(cx).read(cx);
    let mut scored: Vec<(i64, ItemId)> = candidates
        .iter()
        .filter_map(|&id| {
            let item = store.get(id).filter(|i| i.is_visible())?;
            let gain = trend::rise(item, now, cx)?;
            (gain > 0).then_some((gain, id))
        })
        .collect();
    scored.sort_by_key(|&(gain, id)| Reverse((gain, id)));
    scored.into_iter().take(LIMIT).map(|(_, id)| id).collect()
}

impl RisingView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let hub = AppState::hub(cx).clone();
        let scan = cx.spawn(async move |this, cx| {
            loop {
                let ids = hub.active_since(hn_cache::now() - HOUR, CANDIDATES).await;
                if this.update(cx, |this, cx| this.scanned(ids, cx)).is_err() {
                    break;
                }
                cx.background_executor().timer(EVERY).await;
            }
        });
        let mut subs = Vec::from(on_media(cx));
        subs.push(cx.subscribe(&AppState::items(cx), |this, _, changed: &Changed<ItemId>, cx| {
            if changed.touches(&this.watched) {
                if !this.settled || this.shown.is_empty() {
                    this.rerank(cx);
                } else {
                    this.watch(cx);
                }
                cx.notify();
            }
        }));
        subs.push(cx.observe_global::<prefs::Prefs>(|this, cx| this.watch(cx)));
        let heights = Heights::new(cx, |_, _| {});
        Self {
            candidates: Vec::new(),
            shown: Vec::new(),
            pending: None,
            scanned: false,
            settled: false,
            watched: HashSet::new(),
            selected: None,
            scroll: ScrollHandle::new(),
            spots: Spots::default(),
            width: Width::default(),
            heights,
            _scan: scan,
            _subs: subs,
        }
    }

    fn scanned(&mut self, ids: Vec<ItemId>, cx: &mut Context<Self>) {
        self.candidates = ids;
        self.settled |= self.scanned;
        self.scanned = true;
        let ids = self.candidates.clone();
        AppState::items(cx).update(cx, |store, cx| store.ensure(ids, cx));
        self.rerank(cx);
    }

    /// Rank again: straight onto the page while it fills, else behind the pill.
    fn rerank(&mut self, cx: &mut Context<Self>) {
        let latest = rank(&self.candidates, cx);
        if !self.settled || self.shown.is_empty() {
            self.shown = latest;
            self.pending = None;
            let store = AppState::items(cx).read(cx);
            self.settled = self.candidates.iter().all(|id| store.get(*id).is_some());
        } else {
            self.pending = (latest != self.shown).then_some(latest);
        }
        self.watch(cx);
        cx.notify();
    }

    /// Take the waiting ranking (the pill).
    pub(super) fn show_rankings(&mut self, cx: &mut Context<Self>) {
        if let Some(latest) = self.pending.take() {
            self.shown = latest;
            self.watch(cx);
            cx.notify();
        }
    }

    /// Load the shown stories' replies and watch them and the candidates.
    fn watch(&mut self, cx: &mut Context<Self>) {
        let mut watched = cards::ensure(&self.shown, cx);
        watched.extend(self.candidates.iter().copied());
        self.watched = watched;
    }
}

impl Render for RisingView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let shape = Shape::from_prefs(cx);
        let (store, now) = (AppState::items(cx).read(cx), hn_cache::now());
        let tiles: Vec<Tile> = self
            .shown
            .iter()
            .enumerate()
            .filter_map(|(at, &id)| match store.get(id) {
                Some(item) if item.is_visible() => Some(rising_nav::tile(self, store, item.clone(), (at + 1, trend::rise(item, now, cx)), shape, &p)),
                Some(_) => None,
                None => Some(Tile::new(Key::Pending(id), 6, PostSkeleton::new(2))),
            })
            .collect();
        let columns = fit(prefs::get(cx).columns, self.width.get() - 24., 10.);
        let empty = tiles.is_empty();
        let body = div()
            .child(rising_header::header(self, &p, cx))
            .when(!self.scanned, |el| el.children((0..4).map(|_| PostSkeleton::new(2))))
            .when(self.scanned && empty, |el| el.child(rising_header::empty(&p)))
            .child(div().p(px(12.)).relative().child(self.width.probe(cx.weak_entity(), |_, _| {})).when(!empty, |el| el.child(masonry(columns, 10., &self.heights, tiles, true))));
        div()
            .size_full()
            .relative()
            .child(div().id("rising").size_full().overflow_y_scroll().track_scroll(&self.scroll).child(body))
            .child(crate::ui::scrollbar::overlay("rising-scrollbar", &self.scroll))
    }
}

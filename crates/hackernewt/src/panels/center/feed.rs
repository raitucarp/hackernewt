//! A story collection: live ids, 30 stories per page, and under every story
//! its top comments as reply chains in a masonry.
//!
//! Performance: rows are virtualized (only what is on screen is laid out),
//! and the view re-renders only when a batch of changes touches an item it
//! shows. Re-ranking never moves the page under a reader: while scrolled,
//! the new order waits behind a "rankings updated" pill.

use std::collections::HashSet;

use gpui_kit::prelude::*;
use gpui_kit::{Context, ListAlignment, ListState, Render, Subscription, Task, Window, div, list, px};
use hn_api::{ItemId, StoryList};
use hn_sync::{Snapshot, StreamStatus};

use super::feed_rows;
use super::reply_chain;
use crate::state::batch::{Changed, on_media};
use crate::state::{AppState, prefs};
use crate::theme::Palette;
use crate::ui::masonry::Heights;
use crate::ui::measure::Width;

pub const PER_PAGE: usize = 30;
/// Scrolled this far into a story, its header pins to the top.
const STICKY_AFTER: f32 = 120.;

pub struct FeedView {
    pub(super) kind: StoryList,
    pub(super) ids: Vec<ItemId>,
    /// A newer ranking, held while the reader is scrolled down.
    pub(super) pending: Option<Vec<ItemId>>,
    pub(super) page: usize,
    pub(super) status: StreamStatus,
    /// Keyboard selection, by id so re-ranking cannot move it.
    pub(super) selected: Option<ItemId>,
    pub(super) rows: ListState,
    /// The story whose header is pinned, if scrolled into one.
    pub(super) sticky: Option<ItemId>,
    /// The feed's width, for how many masonry columns fit.
    pub(super) width: Width,
    /// Measured tile heights; a change re-measures the rows.
    pub(super) heights: Heights,
    /// Every item this page renders; other changes are ignored.
    watched: HashSet<ItemId>,
    _live: Task<()>,
    _subs: Vec<Subscription>,
}

impl FeedView {
    pub fn new(kind: StoryList, cx: &mut Context<Self>) -> Self {
        let hub = AppState::hub(cx).clone();
        let cached = hub.cached_list(kind);
        let rx = hub.watch_list(kind);
        let live = cx.spawn(async move |this, cx| {
            let ids = cached.await;
            if !ids.is_empty() {
                let _ = this.update(cx, |this, cx| this.set_ids(ids, cx));
            }
            while let Ok(snapshot) = rx.recv_async().await {
                let alive = this.update(cx, |this, cx| match snapshot {
                    Snapshot::Status(status) => {
                        this.status = status;
                        cx.notify();
                    }
                    Snapshot::Data(ids) => this.set_ids(ids, cx),
                });
                if alive.is_err() {
                    break;
                }
            }
        });
        let mut subs = Vec::from(on_media(cx));
        subs.push(cx.subscribe(&AppState::items(cx), |this, _, changed: &Changed<ItemId>, cx| {
            if changed.touches(&this.watched) {
                this.ensure_comments(cx);
                this.rows.remeasure_items(0..this.rows.item_count());
            }
        }));
        // Comment count, chain depth or previews changed: rows change height.
        subs.push(crate::ui::offline_note::follow(cx, |_, _| {}));
        subs.push(cx.observe_global::<prefs::Prefs>(|this, cx| {
            this.ensure_comments(cx);
            this.rows.remeasure_items(0..this.rows.item_count());
        }));
        let rows = ListState::new(0, ListAlignment::Top, px(600.));
        let view = cx.weak_entity();
        // The list is mid-update when this runs, so only ask for a repaint;
        // the pinned story is worked out in render.
        rows.set_scroll_handler(move |_, _, cx| {
            let _ = view.update(cx, |_, cx| cx.notify());
        });
        Self {
            kind,
            ids: Vec::new(),
            pending: None,
            page: 0,
            status: StreamStatus::Connecting,
            selected: None,
            rows,
            sticky: None,
            width: Width::default(),
            heights: Heights::new(cx, |this, _| this.rows.remeasure_items(0..this.rows.item_count())),
            watched: HashSet::new(),
            _live: live,
            _subs: subs,
        }
    }

    pub(super) fn pages(&self) -> usize {
        self.ids.len().div_ceil(PER_PAGE).max(1)
    }

    pub(super) fn page_ids(&self) -> Vec<ItemId> {
        self.ids.iter().skip(self.page * PER_PAGE).take(PER_PAGE).copied().collect()
    }

    fn at_top(&self) -> bool {
        let top = self.rows.logical_scroll_top();
        top.item_ix == 0 && top.offset_in_item < px(40.)
    }

    fn set_ids(&mut self, ids: Vec<ItemId>, cx: &mut Context<Self>) {
        if self.ids.is_empty() || self.at_top() {
            self.apply_ids(ids, cx);
        } else if ids != self.ids {
            self.pending = Some(ids);
            cx.notify();
        }
    }

    /// Take the newest ranking now (the pill, or when at the top).
    pub(super) fn apply_ids(&mut self, ids: Vec<ItemId>, cx: &mut Context<Self>) {
        let window = |v: &[ItemId]| v.iter().skip(self.page * PER_PAGE).take(PER_PAGE).copied().collect::<Vec<_>>();
        let reshaped = window(&self.ids) != window(&ids) || self.rows.item_count() == 0;
        self.ids = ids;
        self.pending = None;
        self.page = self.page.min(self.pages() - 1);
        if reshaped {
            self.rows.reset(self.page_ids().len() + 1);
        }
        self.ensure_comments(cx);
    }

    pub(super) fn set_page(&mut self, page: usize, cx: &mut Context<Self>) {
        self.page = page.min(self.pages() - 1);
        self.selected = None;
        self.sticky = None;
        self.rows.reset(self.page_ids().len() + 1);
        self.ensure_comments(cx);
    }

    fn update_sticky(&mut self) {
        // Board rows are short and carry their own title: nothing to pin.
        if super::boards::Board::of(self.kind).is_some() {
            self.sticky = None;
            return;
        }
        let top = self.rows.logical_scroll_top();
        self.sticky = (top.offset_in_item > px(STICKY_AFTER)).then(|| self.page_ids().get(top.item_ix).copied()).flatten();
    }

    /// Request what the page shows and remember it as the watch set.
    fn ensure_comments(&mut self, cx: &mut Context<Self>) {
        let store = AppState::items(cx);
        let read = store.read(cx);
        let page = self.page_ids();
        let prefs = prefs::get(cx);
        // Boards (Ask, Show, Jobs) list posts without their comments.
        let per_story = if super::boards::Board::of(self.kind).is_some() { 0 } else { prefs.comments_per_story };
        let depth = prefs.chain_depth;
        let mut wanted: Vec<ItemId> = page.clone();
        for story in read.many(&page) {
            if per_story > 0 {
                wanted.extend(story.kids.iter().take(per_story + 2).copied());
            }
            for chain in reply_chain::chains(read, &story, per_story, depth) {
                wanted.extend(chain.iter().map(|c| c.id));
                wanted.extend(reply_chain::frontier(&chain, depth));
            }
        }
        self.watched = wanted.iter().copied().collect();
        store.update(cx, |store, cx| store.ensure(wanted, cx));
        cx.notify();
    }
}

impl Render for FeedView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        self.update_sticky();
        let view = cx.weak_entity();
        let rows = list(self.rows.clone(), move |ix, _, cx| view.update(cx, |this, cx| feed_rows::row(this, ix, cx)).unwrap_or_else(|_| div().into_any_element())).size_full();
        feed_rows::frame(self, rows, &p, cx)
    }
}

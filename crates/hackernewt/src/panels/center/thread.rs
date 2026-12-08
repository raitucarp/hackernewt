//! A thread: parents above, the focused post, the composer, then every
//! direct reply grown into a reply chain and laid out as masonry (see
//! `thread_replies`). Rows are virtualized and fetched as they scroll in.
//! Past the post, a bar with the story stays pinned (see `thread_sticky`).
//! Ctrl+F finds text in every comment (see `thread_find`).

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, ListAlignment, ListState, Render, Subscription, Window, div, list, px};
use std::collections::HashSet;

use hn_api::{Item, ItemId};

use super::ancestry::ancestors;
use super::composer::Composer;
use super::thread_replies;
use crate::state::batch::{Changed, on_media};
use crate::state::{AppState, prefs, reading};
use crate::ui::masonry::Heights;
use crate::ui::measure::Width;
use crate::ui::post::{Density, PostCard};
use crate::ui::scrollbar;
use crate::ui::skeleton::PostSkeleton;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Row {
    Ancestor(ItemId),
    Focus,
    /// How the story's points and comments grew.
    Trend,
    Composer,
    Header,
    /// The first `shown` direct replies, as one masonry.
    Replies,
    /// Reaching this row reveals the next page of replies.
    More,
    /// While finding: a comment that matched.
    Match(ItemId),
}

pub struct ThreadView {
    pub(super) id: ItemId,
    pub(super) list: ListState,
    /// Each row and how much of it was loaded when last laid out.
    pub(super) rows: Vec<(Row, usize)>,
    pub(super) selected: Option<usize>,
    /// Direct replies revealed so far.
    pub(super) shown: usize,
    /// The view's width, for how many masonry columns fit.
    pub(super) width: Width,
    /// Measured reply-chain heights; a change re-measures the rows.
    pub(super) heights: Heights,
    composer: Entity<Composer>,
    pub(super) find: Option<super::thread_find::Find>,
    /// Items this thread shows; changes elsewhere are ignored.
    pub(super) watched: HashSet<ItemId>,
    _subs: Vec<Subscription>,
}

impl ThreadView {
    pub fn new(id: ItemId, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut subs = Vec::from(on_media(cx));
        subs.push(cx.subscribe(&AppState::items(cx), |this, _, changed: &Changed<ItemId>, cx| {
            if changed.touches(&this.watched) {
                this.sync(Some(&changed.0), cx);
            }
        }));
        // Columns or chain depth changed: chunks change shape and height.
        subs.push(cx.observe_global::<prefs::Prefs>(|this, cx| {
            this.sync(None, cx);
            this.list.remeasure_items(0..this.rows.len());
        }));
        let list = ListState::new(0, ListAlignment::Top, px(1200.));
        let composer = cx.new(|cx| Composer::new(id, window, cx));
        let mut this = Self {
            id,
            list,
            rows: Vec::new(),
            selected: None,
            shown: thread_replies::PAGE,
            width: Width::default(),
            heights: Heights::new(cx, |this, _| this.list.remeasure_items(0..this.rows.len())),
            composer,
            find: None,
            watched: HashSet::from([id]),
            _subs: subs,
        };
        this.sync(None, cx);
        cx.defer_in(window, |this, window, cx| this.demo_find(window, cx));
        this
    }

    /// Rebuild rows after the store changed; re-measure only what changed.
    pub(super) fn sync(&mut self, changed: Option<&HashSet<ItemId>>, cx: &mut Context<Self>) {
        let store = AppState::items(cx);
        let (ancestors, missing) = ancestors(store.read(cx), self.id);
        let mut wanted = vec![self.id];
        wanted.extend(missing);
        self.watched = wanted.iter().copied().collect();
        store.update(cx, |store, cx| store.ensure(wanted, cx));
        let found = self.find_matches(cx);
        let shape = super::cards::Shape::from_prefs(cx);
        let read = store.read(cx);
        let Some(item) = read.get(self.id).cloned() else { return };
        let mut next: Vec<(Row, usize)> = ancestors.into_iter().map(|id| (Row::Ancestor(id), read.get(id).is_some() as usize)).collect();
        next.push((Row::Focus, 1));
        if crate::ui::trend::of(&item, cx).is_some() {
            next.push((Row::Trend, 1));
        }
        next.extend([Row::Composer, Row::Header].map(|r| (r, 1)));
        let mut edited: Vec<bool> = next.iter().map(|(r, _)| matches!(r, Row::Ancestor(id) if changed.is_some_and(|c| c.contains(id)))).collect();
        let shown = self.shown.min(item.kids.len());
        if let Some(found) = found {
            edited.extend(found.iter().map(|id| changed.is_some_and(|c| c.contains(id))));
            next.extend(found.into_iter().map(|id| (Row::Match(id), 1)));
        } else {
            let replies = thread_replies::state(read, &item.kids[..shown], shape);
            edited.push(changed.is_some_and(|c| replies.ids.iter().any(|id| c.contains(id))));
            self.watched.extend(replies.ids);
            next.push((Row::Replies, replies.loaded));
            if shown < item.kids.len() {
                edited.push(false);
                next.push((Row::More, item.kids.len() - shown));
            }
        }
        self.watched.extend(next.iter().filter_map(|(r, _)| match r {
            Row::Ancestor(id) => Some(*id),
            _ => None,
        }));
        let same_shape = next.len() == self.rows.len() && next.iter().zip(&self.rows).all(|(a, b)| a.0 == b.0);
        if !same_shape {
            let top = self.list.logical_scroll_top();
            self.list.reset(next.len());
            self.list.scroll_to(top);
        } else {
            for (ix, (now, before)) in next.iter().zip(&self.rows).enumerate() {
                if now.1 != before.1 || edited[ix] {
                    self.list.remeasure_items(ix..ix + 1);
                }
            }
        }
        self.rows = next;
        reading::mark_read(&item, cx);
        crate::state::watching::opened(&item, cx);
        cx.notify();
    }

    pub(super) fn item(&self, id: ItemId, cx: &Context<Self>) -> Option<Item> {
        AppState::items(cx).read(cx).get(id).cloned()
    }

    fn render_row(&mut self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let selected = self.selected == Some(ix);
        let Some(&(row, _)) = self.rows.get(ix) else { return div().into_any_element() };
        // The author of the row above, when it is a parent.
        let parent = match ix.checked_sub(1).and_then(|i| self.rows.get(i)).map(|r| r.0) {
            Some(Row::Ancestor(id)) => self.item(id, cx).map(|i| i.author().to_string()),
            _ => None,
        };
        match row {
            Row::Ancestor(id) => match self.item(id, cx) {
                Some(a) => PostCard::new("ancestor", a).density(Density::Compact).reply_to(parent).selected(selected).into_any_element(),
                None => PostSkeleton::new(2).into_any_element(),
            },
            Row::Focus => match self.item(self.id, cx) {
                Some(item) => {
                    let card = PostCard::new("focus", item).density(Density::Focus).reply_to(parent).framed().selected(selected);
                    div().p(px(12.)).child(card).into_any_element()
                }
                None => PostSkeleton::new(3).into_any_element(),
            },
            Row::Trend => self.item(self.id, cx).and_then(|item| crate::ui::trend::panel(&item, cx)).unwrap_or_else(|| div().into_any_element()),
            Row::Composer => self.composer.clone().into_any_element(),
            Row::Header => self.header_row(cx),
            Row::Replies => self.replies_row(cx),
            Row::More => self.more_row(cx),
            Row::Match(id) => self.match_row(id, cx),
        }
    }
}

impl Render for ThreadView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.rows.is_empty() {
            return div().size_full().children((0..3).map(|_| PostSkeleton::new(3))).into_any_element();
        }
        self.scroll_to_match();
        let view = cx.entity().downgrade();
        let rows = list(self.list.clone(), move |ix, _, cx| {
            let row = view.update(cx, |this, cx| this.render_row(ix, cx)).unwrap_or_else(|_| div().into_any_element());
            div().w_full().child(row).into_any_element()
        })
        .size_full();
        let probe = self.width.probe(cx.weak_entity(), |this, _| this.list.remeasure_items(0..this.rows.len()));
        let pinned = self.pinned(cx);
        let body = div().flex_1().min_h_0().relative().child(probe).child(rows).child(scrollbar::overlay("thread-scrollbar", &self.list)).children(pinned);
        let bar = self.find_bar(cx);
        div().size_full().flex().flex_col().capture_key_down(cx.listener(Self::find_key)).children(bar).child(body).into_any_element()
    }
}

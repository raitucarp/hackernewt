//! A thread: parents above, the focused post, the composer, then every
//! direct reply grown into a reply chain and laid out as masonry (see
//! `thread_replies`). Rows are virtualized and fetched as they scroll in.
//! Past the post, a bar with the story stays pinned (see `thread_sticky`).
//! Ctrl+F finds text in every comment (see `thread_find`); comments new
//! since your last visit are marked and listed (see `thread_new`).

use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, ListAlignment, ListState, Subscription, Window, px};
use std::collections::HashSet;

use hn_api::{Item, ItemId};

use super::ancestry::ancestors;
use super::composer::Composer;
use super::thread_replies;
use crate::state::batch::{Changed, on_media};
use crate::state::{AppState, prefs, reading};
use crate::ui::masonry::Heights;
use crate::ui::measure::Width;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Row {
    Ancestor(ItemId),
    Focus,
    /// How the story's points and comments grew.
    Trend,
    /// Earlier threads about the same link.
    Discussed,
    /// Other stories on the same subject.
    Related,
    Composer,
    Header,
    /// The first `shown` direct replies, as one masonry.
    Replies,
    /// Reaching this row reveals the next page of replies.
    More,
    /// While finding: a comment that matched.
    Match(ItemId),
    /// Reading mode: the story's linked article, or a bar to open it.
    Article,
    /// After every reply: the next story in the feed (see `thread_next`).
    Next,
}

pub struct ThreadView {
    pub(super) id: ItemId,
    pub(super) list: ListState,
    /// Each row and how much of it was loaded when last laid out.
    pub(super) rows: Vec<(Row, usize)>,
    pub(super) selected: Option<usize>,
    /// The reply card picked by j/k, in the replies row; scroll to it
    /// when next drawn if `reveal` is set.
    pub(super) picked: Option<ItemId>,
    pub(super) reveal: bool,
    /// Direct replies revealed so far.
    pub(super) shown: usize,
    /// The view's width, for how many masonry columns fit.
    pub(super) width: Width,
    /// Measured reply-chain heights; a change re-measures the rows.
    pub(super) heights: Heights,
    pub(super) composer: Entity<Composer>,
    pub(super) find: Option<super::thread_find::Find>,
    /// Your last visit before this one, from the reading history.
    pub(super) visit: Option<hn_cache::ReadMark>,
    /// Items this thread shows; changes elsewhere are ignored.
    pub(super) watched: HashSet<ItemId>,
    /// "Show all" pressed on the earlier discussions.
    pub(super) all_discussed: bool,
    /// Where you stopped last time, offered until you scroll (`thread_resume`).
    pub(super) offer: Option<crate::state::resume::Spot>,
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
        subs.push(crate::ui::offline_note::follow(cx, |this, cx| this.sync(None, cx)));
        // An article arrived for reading mode.
        subs.push(cx.observe_global::<crate::state::articles::Articles>(|this, cx| this.sync(None, cx)));
        subs.push(cx.observe_global::<crate::state::discussed::Discussed>(|this, cx| this.sync(None, cx)));
        subs.push(cx.observe_global::<crate::state::related::Related>(|this, cx| this.sync(None, cx)));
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
            picked: None,
            reveal: false,
            shown: thread_replies::PAGE,
            width: Width::default(),
            heights: Heights::new(cx, |this, _| this.list.remeasure_items(0..this.rows.len())),
            composer,
            find: None,
            visit: reading::mark(id, cx),
            watched: HashSet::from([id]),
            offer: crate::state::resume::get(id, cx),
            all_discussed: false,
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
        let after = self.next_story(cx).map(|(_, id)| id);
        wanted.extend(after);
        self.watched = wanted.iter().copied().collect();
        store.update(cx, |store, cx| store.ensure(wanted, cx));
        let found = self.find_matches(cx);
        let article = store.read(cx).get(self.id).and_then(|i| crate::state::articles::readable(i).map(str::to_string));
        if let Some(url) = article.filter(|_| prefs::get(cx).reader) {
            crate::state::articles::ensure(&url, false, cx);
        }
        let shape = self.reply_shape(cx);
        let newest = prefs::get(cx).newest_first;
        let earlier = store.read(cx).get(self.id).cloned().and_then(|item| crate::state::discussed::of(&item, cx));
        let related = store.read(cx).get(self.id).filter(|i| !i.is_comment()).cloned().and_then(|item| crate::state::related::of(&item, cx));
        let read = store.read(cx);
        let Some(item) = read.get(self.id).cloned() else { return };
        let mut next: Vec<(Row, usize)> = ancestors.into_iter().map(|id| (Row::Ancestor(id), read.get(id).is_some() as usize)).collect();
        next.push((Row::Focus, 1));
        if let Some(url) = crate::state::articles::readable(&item) {
            next.push((Row::Article, crate::state::articles::status(url, cx).map_or(0, |s| s.stage())));
        }
        if crate::ui::trend::of(&item, cx).is_some() {
            next.push((Row::Trend, 1));
        }
        if let Some(earlier) = earlier {
            // Its size changes with "Show all", so that re-measures it too.
            next.push((Row::Discussed, earlier.len() * 2 + usize::from(self.all_discussed)));
        }
        if let Some(related) = related {
            next.push((Row::Related, related.len()));
        }
        next.extend([Row::Composer, Row::Header].map(|r| (r, 1)));
        let mut edited: Vec<bool> = next.iter().map(|(r, _)| matches!(r, Row::Ancestor(id) if changed.is_some_and(|c| c.contains(id)))).collect();
        let kids = super::thread_order::ordered(&item.kids, newest);
        let shown = self.shown.min(kids.len());
        if let Some(found) = found {
            edited.extend(found.iter().map(|id| changed.is_some_and(|c| c.contains(id))));
            next.extend(found.into_iter().map(|id| (Row::Match(id), 1)));
        } else {
            let replies = thread_replies::state(read, &kids[..shown], shape);
            edited.push(changed.is_some_and(|c| replies.ids.iter().any(|id| c.contains(id))));
            self.watched.extend(replies.ids);
            next.push((Row::Replies, replies.loaded));
            if shown < kids.len() {
                edited.push(false);
                next.push((Row::More, kids.len() - shown));
            } else if let Some(after) = after {
                edited.push(changed.is_some_and(|c| c.contains(&after)));
                next.push((Row::Next, read.get(after).is_some() as usize));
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
}

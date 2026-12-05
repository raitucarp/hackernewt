//! A thread: parents above, the focused post, the composer, then every
//! direct reply grown into a reply chain and laid out as masonry (see
//! `thread_replies`). Rows are virtualized and fetched as they scroll in.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, ListAlignment, ListState, Render, Subscription, Window, div, list, px};
use std::collections::HashSet;

use hn_api::{Item, ItemId};

use super::ancestry::ancestors;
use super::composer::Composer;
use super::thread_replies;
use crate::state::batch::{Changed, on_media};
use crate::state::{AppState, Route, prefs, reading};
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::measure::Width;
use crate::ui::post::{Density, PostCard};
use crate::ui::scrollbar;
use crate::ui::skeleton::PostSkeleton;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Row {
    Ancestor(ItemId),
    Focus,
    Composer,
    Header,
    /// The first `shown` direct replies, as one masonry.
    Replies,
    /// Reaching this row reveals the next page of replies.
    More,
}

pub struct ThreadView {
    pub(super) id: ItemId,
    list: ListState,
    /// Each row and how much of it was loaded when last laid out.
    rows: Vec<(Row, usize)>,
    selected: Option<usize>,
    /// Direct replies revealed so far.
    pub(super) shown: usize,
    /// The view's width, for how many masonry columns fit.
    pub(super) width: Width,
    composer: Entity<Composer>,
    /// Items this thread shows; changes elsewhere are ignored.
    watched: HashSet<ItemId>,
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
        let mut this =
            Self { id, list, rows: Vec::new(), selected: None, shown: thread_replies::PAGE, width: Width::default(), composer, watched: HashSet::from([id]), _subs: subs };
        this.sync(None, cx);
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
        let depth = prefs::get(cx).chain_depth;
        let read = store.read(cx);
        let Some(item) = read.get(self.id).cloned() else { return };
        let mut next: Vec<(Row, usize)> = ancestors.into_iter().map(|id| (Row::Ancestor(id), read.get(id).is_some() as usize)).collect();
        next.extend([Row::Focus, Row::Composer, Row::Header].map(|r| (r, 1)));
        let mut edited: Vec<bool> = next.iter().map(|(r, _)| matches!(r, Row::Ancestor(id) if changed.is_some_and(|c| c.contains(id)))).collect();
        let shown = self.shown.min(item.kids.len());
        let replies = thread_replies::state(read, &item.kids[..shown], depth);
        edited.push(changed.is_some_and(|c| replies.ids.iter().any(|id| c.contains(id))));
        self.watched.extend(replies.ids);
        next.push((Row::Replies, replies.loaded));
        if shown < item.kids.len() {
            edited.push(false);
            next.push((Row::More, item.kids.len() - shown));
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
        cx.notify();
    }

    pub(super) fn item(&self, id: ItemId, cx: &Context<Self>) -> Option<Item> {
        AppState::items(cx).read(cx).get(id).cloned()
    }

    fn render_row(&mut self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let p = *Palette::get(cx);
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
            Row::Composer => self.composer.clone().into_any_element(),
            Row::Header => {
                let total = self.item(self.id, cx).map(|i| i.kids.len()).unwrap_or_default();
                let label = div().flex().items_center().gap(px(8.)).px(px(16.)).py(px(10.)).text_sm().text_color(p.muted);
                label.child(glyph(AppIcon::Comment, 14., p.ember)).child(format!("{total} replies")).into_any_element()
            }
            Row::Replies => self.replies_row(cx),
            Row::More => self.more_row(cx),
        }
    }

    /// Move the keyboard selection by `delta` over posts (not the header).
    pub fn select(&mut self, delta: isize, cx: &mut Context<Self>) {
        let selectable: Vec<usize> = self.rows.iter().enumerate().filter(|(_, (r, _))| matches!(r, Row::Ancestor(_) | Row::Focus)).map(|(ix, _)| ix).collect();
        let focus = self.rows.iter().position(|(r, _)| *r == Row::Focus).unwrap_or(0);
        let at = self.selected.and_then(|s| selectable.iter().position(|ix| *ix == s));
        let next = match at {
            Some(pos) => (pos as isize + delta).clamp(0, selectable.len() as isize - 1) as usize,
            None => selectable.iter().position(|ix| *ix == focus).unwrap_or(0),
        };
        if let Some(&ix) = selectable.get(next) {
            self.selected = Some(ix);
            self.list.scroll_to_reveal_item(ix);
            cx.notify();
        }
    }

    pub fn open_selected(&mut self, cx: &mut Context<Self>) {
        match self.selected.and_then(|ix| self.rows.get(ix)).map(|r| r.0) {
            Some(Row::Ancestor(id)) => AppState::go(Route::Item(id), cx),
            _ => self.open_link(cx),
        }
    }

    pub fn open_link(&mut self, cx: &mut Context<Self>) {
        if let Some(item) = self.item(self.id, cx) {
            reading::mark_read(&item, cx);
            crate::util::browser::open(&item.link(), cx);
        }
    }
}

impl Render for ThreadView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.rows.is_empty() {
            return div().size_full().children((0..3).map(|_| PostSkeleton::new(3))).into_any_element();
        }
        let view = cx.entity().downgrade();
        let rows = list(self.list.clone(), move |ix, _, cx| {
            let row = view.update(cx, |this, cx| this.render_row(ix, cx)).unwrap_or_else(|_| div().into_any_element());
            div().w_full().child(row).into_any_element()
        })
        .size_full();
        let probe = self.width.probe(cx.weak_entity(), |this, _| this.list.remeasure_items(0..this.rows.len()));
        div().size_full().relative().child(probe).child(rows).child(scrollbar::overlay("thread-scrollbar", &self.list)).into_any_element()
    }
}

//! The Saved page: bookmarks from every collection, or one collection's,
//! as framed masonry cards. Items load like anywhere else; until they do,
//! the title and author kept in the collections file stand in. A box in
//! the bar filters them by words (see `saved_find`), a row of chips by
//! your tags (see `saved_tags`), and select mode acts on many at once
//! (see `saved_select`). One collection, unfiltered, shows its own order
//! with buttons to change it (see `saved_order`), and keys too (see
//! `saved_keys`).

#[path = "saved_keys.rs"]
mod saved_keys;
#[path = "saved_listen.rs"]
mod saved_listen;
#[path = "saved_order.rs"]
mod saved_order;
#[path = "saved_select.rs"]
mod saved_select;
#[path = "saved_stub.rs"]
mod saved_stub;
#[path = "saved_tags.rs"]
mod saved_tags;

use std::collections::{BTreeSet, HashSet};

use gpui_kit::component::input::InputState;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Render, SharedString, Subscription, Window, div, px};
use hn_api::ItemId;

use super::card_nav::CardNav;
use super::cards::{self, Shape};
use super::saved_bar;
use crate::state::batch::{Changed, on_media};
use crate::state::collections::{self, Bookmark, Collections};
use crate::state::{AppState, prefs};
use crate::theme::Palette;
use crate::ui::masonry::{Heights, Tile, fit, masonry};
use crate::ui::measure::Width;

pub struct SavedView {
    /// The collection shown; `None` for every bookmark.
    pub(super) filter: Option<String>,
    /// Words that every bookmark shown must hold.
    pub(super) query: Entity<InputState>,
    /// The tag every bookmark shown must carry.
    pub(super) tag: Option<String>,
    /// Whether clicks pick cards rather than open them, and those picked.
    pub(super) selecting: bool,
    pub(super) picked: BTreeSet<ItemId>,
    /// The card j and k selected, and the page's scroll.
    pub(super) nav: CardNav,
    /// The bookmarks and the replies drawn under them.
    watched: HashSet<ItemId>,
    width: Width,
    heights: Heights,
    _subs: Vec<Subscription>,
}

impl SavedView {
    pub fn new(filter: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut subs = Vec::from(on_media(cx));
        let (query, typed) = super::saved_find::input(window, cx);
        subs.push(typed);
        subs.push(cx.observe_global::<Collections>(|this, cx| this.ensure(cx)));
        subs.push(cx.observe_global::<prefs::Prefs>(|this, cx| this.ensure(cx)));
        subs.push(cx.subscribe(&AppState::items(cx), |this, _, changed: &Changed<ItemId>, cx| {
            if changed.touches(&this.watched) {
                this.ensure(cx);
            }
        }));
        let mut this = Self {
            filter,
            query,
            tag: None,
            selecting: false,
            picked: BTreeSet::new(),
            nav: CardNav::default(),
            watched: HashSet::new(),
            width: Width::default(),
            heights: Heights::new(cx, |_, _| {}),
            _subs: subs,
        };
        this.ensure(cx);
        this
    }

    /// The bookmarks on screen, newest first.
    pub(super) fn marks(&self, cx: &gpui_kit::App) -> Vec<Bookmark> {
        let lib = collections::library(cx);
        match self.filter.as_deref().and_then(|id| lib.get(id)) {
            Some(c) => c.items.clone(),
            None => lib.all(),
        }
    }

    /// The bookmarks that pass the tag and the words typed.
    pub(super) fn shown(&self, cx: &gpui_kit::App) -> Vec<Bookmark> {
        let (store, lib) = (AppState::items(cx).read(cx), collections::library(cx));
        let words = super::saved_find::words(self.query.read(cx).value().trim());
        let tagged = |m: &Bookmark| self.tag.as_ref().is_none_or(|t| lib.tags(m.id).contains(t));
        self.marks(cx).into_iter().filter(|m| tagged(m) && super::saved_find::matches(&words, m, store.get(m.id), lib.note(m.id), lib.tags(m.id))).collect()
    }

    pub(super) fn show(&mut self, filter: Option<String>, cx: &mut Context<Self>) {
        self.filter = filter;
        self.picked.clear();
        self.ensure(cx);
    }

    pub(super) fn set_selecting(&mut self, on: bool, cx: &mut Context<Self>) {
        self.selecting = on;
        self.picked.clear();
        cx.notify();
    }

    fn toggle_pick(&mut self, id: ItemId, cx: &mut Context<Self>) {
        if !self.picked.remove(&id) {
            self.picked.insert(id);
        }
        cx.notify();
    }

    fn ensure(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<ItemId> = self.marks(cx).iter().map(|b| b.id).collect();
        self.watched = cards::ensure(&ids, cx);
        cx.notify();
    }
}

impl Render for SavedView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.tag = crate::panels::palette::tags::take(crate::panels::palette::tags::Page::Saved, cx).or(self.tag.take());
        let p = *Palette::get(cx);
        let marks = self.shown(cx);
        let shape = Shape::from_prefs(cx);
        let store = AppState::items(cx).read(cx);
        let typed = self.query.read(cx).value().trim().to_string();
        let lib = collections::library(cx);
        let weak = cx.weak_entity();
        let ordered = self.filter.clone().filter(|_| typed.is_empty() && self.tag.is_none() && !self.selecting).map(SharedString::from);
        let total = marks.len();
        let tiles: Vec<Tile> = marks
            .iter()
            .enumerate()
            .map(|(rank, mark)| {
                let tile = match store.get(mark.id).filter(|i| i.is_visible()) {
                    Some(item) => cards::tile("saved", store, item.clone(), shape, &p),
                    None => saved_stub::stand_in(mark, &p),
                };
                let tile = match &ordered {
                    Some(collection) if total > 1 => saved_order::ranked(tile, mark.id, rank, total, collection, &p),
                    _ => tile,
                };
                let tile = super::saved_note::noted(tile, mark.id, lib.note(mark.id), &p);
                let tile = super::saved_due::due(tile, mark.id, crate::state::read_by::get(mark.id, cx), &p);
                let tile = saved_tags::under(tile, mark.id, lib.tags(mark.id), self.tag.as_deref(), &weak, &p);
                let tile = Tile { element: self.nav.ring(mark.id, div().child(tile.element), &p).into_any_element(), ..tile };
                if self.selecting {
                    saved_select::wrap(tile, mark.id, self.picked.contains(&mark.id), &weak, &p)
                } else {
                    tile
                }
            })
            .collect();
        let empty = tiles.is_empty();
        let narrowed = !typed.is_empty() || self.tag.is_some();
        let tags = saved_tags::row(self, &p, cx);
        let strip = self.selecting.then(|| saved_select::strip(self, &p, cx));
        let later = collections::library(cx).get(crate::state::read_later::ID).filter(|_| self.filter.as_deref() == Some(crate::state::read_later::ID)).map(|c| c.items.len());
        let listen = later.and_then(|n| saved_listen::strip(n, &p, cx));
        let tools = later.and_then(|_| saved_listen::tools::strip(&p, cx));
        let columns = fit(prefs::get(cx).columns, self.width.get() - 24., 10.);
        let scroll = div().id("saved-scroll").size_full().overflow_y_scroll().track_scroll(&self.nav.scroll);
        let bar = crate::ui::scrollbar::overlay("saved-scrollbar", &self.nav.scroll);
        div().size_full().flex().flex_col().child(saved_bar::bar(self, &p, cx)).children(listen).children(tools).children(tags).children(strip).child(
            div().flex_1().min_h_0().relative().child(bar).child(scroll.child(div().p(px(12.)).relative().child(self.width.probe(cx.weak_entity(), |_, _| {})).map(|el| {
                if empty && narrowed {
                    let what = if typed.is_empty() { String::new() } else { format!(" match “{typed}”") };
                    let tagged = self.tag.as_ref().map(|t| format!(" tagged #{t}")).unwrap_or_default();
                    el.child(div().p(px(8.)).text_sm().text_color(p.muted).child(format!("No saved posts{tagged}{what}.")))
                } else if empty {
                    el.child(div().p(px(8.)).text_sm().text_color(p.muted).child("Nothing here yet. Use the bookmark under any story or comment, or right-click it → Save to."))
                } else {
                    el.child(masonry(columns, 10., &self.heights, tiles, true))
                }
            }))),
        )
    }
}

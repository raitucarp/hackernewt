//! The Saved page: bookmarks from every collection, or one collection's,
//! as framed masonry cards. Items load like anywhere else; until they do,
//! the title and author kept in the collections file stand in. A box in
//! the bar filters them by words (see `saved_find`), a row of chips by
//! your tags (see `saved_tags`), and select mode acts on many at once
//! (see `saved_select`).

#[path = "saved_listen.rs"]
mod saved_listen;
#[path = "saved_select.rs"]
mod saved_select;
#[path = "saved_tags.rs"]
mod saved_tags;

use std::collections::{BTreeSet, HashSet};

use gpui_kit::component::input::InputState;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Render, SharedString, Subscription, Window, div, px};
use hn_api::ItemId;

use super::cards::{self, Shape};
use super::saved_bar;
use crate::state::batch::{Changed, on_media};
use crate::state::collections::{self, Bookmark, Collections};
use crate::state::{AppState, Route, prefs};
use crate::theme::{Palette, gradient};
use crate::ui::masonry::{Heights, Key, Tile, fit, masonry};
use crate::ui::measure::Width;
use crate::ui::reach::Reach as _;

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

/// A bookmark whose item has not loaded (or no longer exists).
fn stand_in(mark: &Bookmark, p: &Palette) -> Tile {
    let id = mark.id;
    let title = if mark.title.is_empty() { format!("Item {id}") } else { mark.title.clone() };
    let card = div()
        .id(SharedString::from(format!("saved-stub-{id}")))
        .flex()
        .flex_col()
        .gap(px(4.))
        .p(px(14.))
        .rounded(px(16.))
        .border_1()
        .border_color(p.border)
        .bg(gradient::panel(p, 160.))
        .cursor_pointer()
        .reach("Open thread", p)
        .hover(|el| el.bg(p.surface_hover))
        .on_click(move |_, _, cx| AppState::go(Route::Item(id), cx))
        .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(title))
        .child(
            div()
                .flex()
                .gap(px(4.))
                .text_xs()
                .text_color(p.muted)
                .when(!mark.by.is_empty(), |el| el.child("by").child(crate::ui::user_name::UserName::new(format!("pending-{id}"), mark.by.clone()).color(p.muted)).child("·"))
                .child(format!("#{id}")),
        );
    Tile::new(Key::Pending(id), 4, card)
}

impl Render for SavedView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let marks = self.shown(cx);
        let shape = Shape::from_prefs(cx);
        let store = AppState::items(cx).read(cx);
        let typed = self.query.read(cx).value().trim().to_string();
        let lib = collections::library(cx);
        let weak = cx.weak_entity();
        let tiles: Vec<Tile> = marks
            .iter()
            .map(|mark| {
                let tile = match store.get(mark.id).filter(|i| i.is_visible()) {
                    Some(item) => cards::tile("saved", store, item.clone(), shape, &p),
                    None => stand_in(mark, &p),
                };
                let tile = super::saved_note::noted(tile, mark.id, lib.note(mark.id), &p);
                let tile = saved_tags::under(tile, mark.id, lib.tags(mark.id), self.tag.as_deref(), &weak, &p);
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
        let columns = fit(prefs::get(cx).columns, self.width.get() - 24., 10.);
        div().size_full().flex().flex_col().child(saved_bar::bar(self, &p, cx)).children(listen).children(tags).children(strip).child(
            div().id("saved-scroll").flex_1().min_h_0().overflow_y_scrollbar().child(div().p(px(12.)).relative().child(self.width.probe(cx.weak_entity(), |_, _| {})).map(|el| {
                if empty && narrowed {
                    let what = if typed.is_empty() { String::new() } else { format!(" match “{typed}”") };
                    let tagged = self.tag.as_ref().map(|t| format!(" tagged #{t}")).unwrap_or_default();
                    el.child(div().p(px(8.)).text_sm().text_color(p.muted).child(format!("No saved posts{tagged}{what}.")))
                } else if empty {
                    el.child(div().p(px(8.)).text_sm().text_color(p.muted).child("Nothing here yet. Use the bookmark under any story or comment, or right-click it → Save to."))
                } else {
                    el.child(masonry(columns, 10., &self.heights, tiles, true))
                }
            })),
        )
    }
}

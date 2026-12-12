//! "Following": the recent stories and comments of the people you follow,
//! newest first, as conversation cards in a masonry. A row of chips on top
//! narrows it to one person; they can be ordered by when each usually
//! posts (see `following_hours`). Each person's newest posts come from their
//! profile, which the live profile updates keep fresh.

use std::collections::HashSet;

use gpui_kit::prelude::*;
use gpui_kit::{Context, Render, ScrollHandle, Subscription, Window, div, px};
use hn_api::{Item, ItemId};

use super::cards::{self, Shape};
use super::following_parts::{chip, empty, replies};
#[path = "following_hours.rs"]
mod hours;
use crate::state::batch::{Changed, on_media};
use crate::state::{AppState, follows, prefs};
use crate::theme::Palette;
use crate::ui::masonry::{Heights, Tile, fit, masonry};
use crate::ui::measure::Width;

/// Newest posts taken from each person.
const PER_PERSON: usize = 12;
/// Most cards on the page.
const MOST: usize = 120;

pub struct FollowingView {
    /// Only this person's posts, when a chip is picked.
    only: Option<String>,
    /// Who was followed when the posts were last asked for.
    names: Vec<String>,
    watched: HashSet<ItemId>,
    /// Posts that were new to you when they reached this page, marked New.
    fresh: HashSet<ItemId>,
    scroll: ScrollHandle,
    width: Width,
    heights: Heights,
    _subs: Vec<Subscription>,
}

impl FollowingView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut subs = Vec::from(on_media(cx));
        subs.push(cx.subscribe(&AppState::users(cx), |this, _, changed: &Changed<String>, cx| {
            if changed.touches(&this.names) {
                this.take_unseen(cx);
                this.ensure(cx);
            }
        }));
        subs.push(cx.subscribe(&AppState::items(cx), |this, _, changed: &Changed<ItemId>, cx| {
            if changed.touches(&this.watched) {
                this.ensure(cx);
            }
        }));
        let mut this = Self {
            only: None,
            names: Vec::new(),
            watched: HashSet::new(),
            fresh: HashSet::new(),
            scroll: ScrollHandle::new(),
            width: Width::default(),
            heights: Heights::new(cx, |_, _| {}),
            _subs: subs,
        };
        this.take_unseen(cx);
        this.refresh(cx);
        this
    }

    /// Posts you hadn't seen are on screen now: mark them New here, and
    /// clear the count on the Following row.
    fn take_unseen(&mut self, cx: &mut Context<Self>) {
        let unseen = follows::unseen(cx);
        if !unseen.is_empty() {
            self.fresh.extend(unseen);
            follows::mark_all_seen(cx);
        }
    }

    /// Fetch everyone's profile again for their newest posts.
    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.names = follows::list(cx).names();
        let names = self.names.clone();
        AppState::users(cx).update(cx, |users, cx| {
            names.iter().for_each(|n| users.ensure_user(n, cx));
            users.refresh(&names, cx);
        });
        if hours::on(cx) {
            names.iter().for_each(|n| crate::state::activity::ensure(n, cx));
        }
        self.ensure(cx);
    }

    /// The newest posts of everyone shown, and the replies under them.
    fn roots(&self, cx: &gpui_kit::App) -> Vec<ItemId> {
        let users = AppState::users(cx).read(cx);
        let shown = self.names.iter().filter(|n| self.only.as_ref().is_none_or(|only| only == *n));
        shown.filter_map(|n| users.user(n)).flat_map(|u| u.submitted.iter().take(PER_PERSON).copied()).collect()
    }

    fn ensure(&mut self, cx: &mut Context<Self>) {
        let roots = self.roots(cx);
        self.watched = cards::ensure(&roots, cx);
        cx.notify();
    }

    fn pick(&mut self, only: Option<String>, cx: &mut Context<Self>) {
        self.only = only;
        self.scroll.scroll_to_item(0);
        self.ensure(cx);
    }
}

fn readable(item: &Item) -> bool {
    item.is_visible() && (item.title.is_some() || item.text.is_some())
}

impl Render for FollowingView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        if follows::list(cx).names() != self.names {
            self.only = None;
            self.refresh(cx);
        }
        let shape = Shape::from_prefs(cx);
        let roots = self.roots(cx);
        let store = AppState::items(cx).read(cx);
        let mut posts: Vec<Item> = store.many(&roots).into_iter().filter(readable).collect();
        posts.sort_by_key(|item| std::cmp::Reverse(item.time));
        posts.truncate(MOST);
        let count = posts.len();
        let fresh = posts.iter().filter(|item| self.fresh.contains(&item.id)).count();
        let users = AppState::users(cx).read(cx);
        let new_of = |name: &str| users.user(name).map_or(0, |u| u.submitted.iter().take(PER_PERSON).filter(|id| self.fresh.contains(id)).count());
        let news: Vec<usize> = self.names.iter().map(|name| new_of(name)).collect();
        let tiles: Vec<Tile> = posts
            .into_iter()
            .map(|item| {
                let marked = self.fresh.contains(&item.id);
                let line = replies(&item, &p, cx);
                let Tile { key, estimate, element } = cards::tile_marked("following", store, item, shape, marked, &p);
                match line {
                    Some(line) => Tile::new(key, estimate + 1, div().flex().flex_col().gap(px(6.)).child(line).child(element)),
                    None => Tile::new(key, estimate, element),
                }
            })
            .collect();
        let columns = fit(prefs::get(cx).columns, self.width.get() - 24., 10.);
        let names = self.names.clone();
        let mut chips = vec![
            chip("following-all".into(), "Everyone".into(), None, 0, self.only.is_none(), &p, cx).on_click(cx.listener(|this, _, _, cx| this.pick(None, cx))).into_any_element(),
        ];
        for (ix, hour) in hours::order(&names, cx) {
            let (name, new) = (&names[ix], news[ix]);
            let pick = name.clone();
            let active = self.only.as_deref() == Some(name.as_str());
            chips.push(
                chip(format!("following-{name}"), hours::label(name, hour), Some(name), new, active, &p, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.pick(Some(pick.clone()), cx)))
                    .into_any_element(),
            );
        }
        let people = format!("{} {}", names.len(), if names.len() == 1 { "person" } else { "people" });
        let bar = div()
            .flex()
            .flex_none()
            .flex_wrap()
            .items_center()
            .gap(px(6.))
            .px(px(14.))
            .py(px(10.))
            .border_b_1()
            .border_color(p.hairline)
            .child(div().mr(px(6.)).text_xs().text_color(p.subtle).child(match fresh {
                0 => format!("{people} · {count} recent posts"),
                n => format!("{people} · {count} recent posts · {n} new"),
            }))
            .child(hours::button(&names, &p, cx))
            .children(chips);
        let body = div().p(px(12.)).relative().child(self.width.probe(cx.weak_entity(), |_, _| {})).map(|el| {
            if names.is_empty() {
                el.child(empty(&p))
            } else if count == 0 {
                el.child(div().p(px(8.)).text_sm().text_color(p.muted).child("Loading their newest posts…"))
            } else {
                el.child(masonry(columns, 10., &self.heights, tiles, false))
            }
        });
        div().size_full().flex().flex_col().when(!names.is_empty(), |el| el.child(bar)).child(
            div()
                .flex_1()
                .min_h_0()
                .relative()
                .child(div().id("following-scroll").size_full().overflow_y_scroll().track_scroll(&self.scroll).child(body))
                .child(crate::ui::scrollbar::overlay("following-scrollbar", &self.scroll)),
        )
    }
}

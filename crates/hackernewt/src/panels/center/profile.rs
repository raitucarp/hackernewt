//! A user's profile: the header (see `profile_header`), then recent
//! activity as masonry conversation cards (see `cards`). Once the header
//! scrolls away a compact bar with the same facts stays pinned on top.

use std::collections::HashSet;

use gpui_kit::prelude::*;
use gpui_kit::{Context, Render, ScrollHandle, SharedString, Subscription, Window, div, px};
use hn_api::{Item, ItemId};

use super::cards::{self, Shape};
use super::profile_header;
use crate::state::batch::{Changed, on_media};
use crate::state::{AppState, prefs};
use crate::theme::Palette;
use crate::ui::masonry::{Heights, fit, masonry};
use crate::ui::measure::Width;
use crate::ui::skeleton::PostSkeleton;

/// Posts shown at first, and how many more each "Show more" adds.
const STEP: usize = 30;

pub struct ProfileView {
    name: SharedString,
    /// Submissions on screen; other item changes are ignored.
    shown: Vec<ItemId>,
    /// How many of their newest posts to show.
    limit: usize,
    /// Those and the replies drawn under them.
    watched: HashSet<ItemId>,
    scroll: ScrollHandle,
    width: Width,
    heights: Heights,
    _subs: Vec<Subscription>,
}

impl ProfileView {
    pub fn new(name: String, cx: &mut Context<Self>) -> Self {
        let users = AppState::users(cx);
        users.update(cx, |store, cx| store.ensure_user(&name, cx));
        let mut subs = Vec::from(on_media(cx));
        subs.push(cx.subscribe(&users, |this, _, changed: &Changed<String>, cx| {
            if changed.0.contains(this.name.as_ref()) {
                this.ensure_submissions(cx);
            }
        }));
        subs.push(cx.subscribe(&AppState::items(cx), |this, _, changed: &Changed<ItemId>, cx| {
            if changed.touches(&this.watched) {
                this.watched = cards::ensure(&this.shown, cx);
                cx.notify();
            }
        }));
        subs.push(crate::ui::offline_note::follow(cx, |this, cx| {
            AppState::users(cx).update(cx, |store, cx| store.ensure_user(&this.name, cx));
            this.ensure_submissions(cx);
        }));
        subs.push(cx.observe_global::<prefs::Prefs>(|this, cx| this.watched = cards::ensure(&this.shown, cx)));
        let mut this = Self {
            name: name.into(),
            shown: Vec::new(),
            limit: STEP,
            watched: HashSet::new(),
            scroll: ScrollHandle::new(),
            width: Width::default(),
            heights: Heights::new(cx, |_, _| {}),
            _subs: subs,
        };
        this.ensure_submissions(cx);
        this
    }

    fn ensure_submissions(&mut self, cx: &mut Context<Self>) {
        let ids = AppState::users(cx).read(cx).user(&self.name).map(|u| u.submitted.iter().take(self.limit).copied().collect::<Vec<_>>());
        if let Some(ids) = ids {
            self.watched = cards::ensure(&ids, cx);
            self.shown = ids;
        }
        cx.notify();
    }
}

impl ProfileView {
    /// Show `STEP` more of their posts.
    pub(super) fn show_more(&mut self, cx: &mut Context<Self>) {
        self.limit += STEP;
        self.ensure_submissions(cx);
    }
}

impl Render for ProfileView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let user = AppState::users(cx).read(cx).user(&self.name).cloned();
        let header = profile_header::full(&self.name, user.as_ref(), &p, cx);
        let pinned = (f32::from(-self.scroll.offset().y) > profile_header::PIN_AFTER).then(|| profile_header::pinned(&self.name, user.as_ref(), &p, cx));
        let recent: Vec<Item> = user.as_ref().map(|u| AppState::items(cx).read(cx).many(&u.submitted[..u.submitted.len().min(self.limit)])).unwrap_or_default();
        let state = super::profile_states::State::of(&self.name, user.as_ref(), &recent, self.limit, cx);
        let recent: Vec<Item> = recent.into_iter().filter(Item::is_visible).collect();
        let loading = state == super::profile_states::State::Loading;
        let offline = crate::ui::offline_note::offline(cx);
        let shape = Shape::from_prefs(cx);
        let note = super::profile_states::note(&state, &self.name, &p, cx);
        let more = super::profile_states::more(&state, user.as_ref(), self.limit, &p, cx);
        let store = AppState::items(cx).read(cx);
        let page = div()
            .id(SharedString::from(format!("profile-{}", self.name)))
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(header)
            .child(
                div()
                    .px(px(16.))
                    .py(px(10.))
                    .border_y_1()
                    .border_color(p.hairline)
                    .text_sm()
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child("Recent activity"),
            )
            .when(loading && offline, |el| el.child(crate::ui::offline_note::note("this profile", &p)))
            .when(loading && !offline, |el| el.children((0..4).map(|_| PostSkeleton::new(2))))
            .children(note)
            .child(div().p(px(12.)).relative().child(self.width.probe(cx.weak_entity(), |_, _| {})).child(masonry(
                fit(prefs::get(cx).columns, self.width.get() - 24., 10.),
                10.,
                &self.heights,
                recent.into_iter().map(|item| cards::tile("profile", store, item, shape, &p)).collect(),
                true,
            )))
            .children(more);
        div().size_full().relative().child(page).child(crate::ui::scrollbar::overlay("profile-scrollbar", &self.scroll)).children(pinned)
    }
}

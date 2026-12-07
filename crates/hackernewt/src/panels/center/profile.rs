//! A user's profile: banner, avatar, stats, about, and recent activity as
//! masonry conversation cards (see `cards`).

use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Render, SharedString, Subscription, Window, div, px};
use hn_api::{Item, ItemId, endpoints};

use super::cards::{self, Shape};
use crate::state::batch::{Changed, on_media};
use crate::state::{AppState, prefs};
use crate::theme::Palette;
use crate::ui::avatar::face;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::masonry::{Heights, fit, masonry};
use crate::ui::measure::Width;
use crate::ui::skeleton::PostSkeleton;
use crate::util::{format, time};
use std::collections::HashSet;

const RECENT: usize = 30;

pub struct ProfileView {
    name: SharedString,
    /// Submissions on screen; other item changes are ignored.
    shown: Vec<ItemId>,
    /// Those and the replies drawn under them.
    watched: HashSet<ItemId>,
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
        subs.push(cx.observe_global::<prefs::Prefs>(|this, cx| this.watched = cards::ensure(&this.shown, cx)));
        let mut this = Self { name: name.into(), shown: Vec::new(), watched: HashSet::new(), width: Width::default(), heights: Heights::new(cx, |_, _| {}), _subs: subs };
        this.ensure_submissions(cx);
        this
    }

    fn ensure_submissions(&mut self, cx: &mut Context<Self>) {
        let ids = AppState::users(cx).read(cx).user(&self.name).map(|u| u.submitted.iter().take(RECENT).copied().collect::<Vec<_>>());
        if let Some(ids) = ids {
            self.watched = cards::ensure(&ids, cx);
            self.shown = ids;
        }
        cx.notify();
    }
}

fn stat(value: String, label: &'static str, p: &Palette) -> impl IntoElement {
    div().flex().gap(px(4.)).text_sm().child(div().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child(value)).child(div().text_color(p.muted).child(label))
}

impl Render for ProfileView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let user = AppState::users(cx).read(cx).user(&self.name).cloned();
        let avatar = face(&self.name, 96., cx).border_4().border_color(p.surface);
        let name = self.name.clone();
        let header = div()
            .flex()
            .flex_col()
            .child(div().h(px(110.)).bg(p.surface_sunken).border_b_1().border_color(p.hairline))
            .child(
                div().px(px(20.)).mt(px(-48.)).flex().items_end().justify_between().child(avatar).child(
                    div()
                        .id("profile-web")
                        .mb(px(8.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .px(px(14.))
                        .h(px(32.))
                        .rounded_full()
                        .border_1()
                        .border_color(p.border)
                        .text_sm()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .cursor_pointer()
                        .hover(|el| el.bg(p.surface_hover))
                        .on_click(move |_, _, cx| crate::util::browser::open(&endpoints::user_web(&name), cx))
                        .child(glyph(AppIcon::Globe, 14., p.text))
                        .child("View on HN"),
                ),
            )
            .child(
                div()
                    .px(px(20.))
                    .pt(px(12.))
                    .pb(px(16.))
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().text_xl().font_weight(gpui_kit::FontWeight::EXTRA_BOLD).text_color(p.text).child(self.name.clone()))
                            .child(div().text_sm().text_color(p.muted).child(format!("@{}", self.name))),
                    )
                    .when_some(user.as_ref().and_then(|u| u.about.clone()).filter(|a| !a.trim().is_empty()), |el, about| {
                        el.child(div().text_sm().text_color(p.text).child(crate::ui::rich_text::markdown_view(
                            format!("profile-about-{}", self.name),
                            crate::util::html_cache::prepared(&about).markdown,
                            &p,
                        )))
                    })
                    .when_some(user.as_ref(), |el, u| {
                        el.child(div().flex().items_center().gap(px(6.)).text_sm().text_color(p.muted).child(glyph(AppIcon::Calendar, 14., p.muted)).child(time::joined(u.created)))
                            .child(div().flex().gap(px(18.)).child(stat(format::compact(u.karma), "karma", &p)).child(stat(
                                format::compact(u.submitted.len() as i64),
                                "submissions",
                                &p,
                            )))
                    }),
            )
            .context_menu({
                let (name, user) = (self.name.to_string(), user.clone());
                move |menu, _, _| crate::ui::item_menu::for_user(menu, &name, user.as_ref())
            });
        let recent: Vec<Item> = user
            .as_ref()
            .map(|u| AppState::items(cx).read(cx).many(&u.submitted[..u.submitted.len().min(RECENT)]))
            .unwrap_or_default()
            .into_iter()
            .filter(Item::is_visible)
            .collect();
        let loading = user.is_none() || recent.is_empty();
        let shape = Shape::from_prefs(cx);
        let store = AppState::items(cx).read(cx);
        div()
            .id(SharedString::from(format!("profile-{}", self.name)))
            .size_full()
            .overflow_y_scrollbar()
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
            .when(loading, |el| el.children((0..4).map(|_| PostSkeleton::new(2))))
            .child(div().p(px(12.)).relative().child(self.width.probe(cx.weak_entity(), |_, _| {})).child(masonry(
                fit(prefs::get(cx).columns, self.width.get() - 24., 10.),
                10.,
                &self.heights,
                recent.into_iter().map(|item| cards::tile("profile", store, item, shape, &p)).collect(),
                true,
            )))
    }
}

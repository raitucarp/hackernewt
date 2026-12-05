//! What pops up while the pointer rests on a link in a post: the page's
//! preview card, or for a Hacker News item, the story or comment itself.

use std::hash::{DefaultHasher, Hash, Hasher};

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, AnyView, App, Context, Render, SharedString, Subscription, Window, div, px};
use hn_api::ItemId;

use crate::state::batch::Changed;
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::link_preview::LinkPreview;
use crate::ui::post::{Density, PostCard};
use crate::util::links;

const WIDTH: f32 = 360.;

pub struct LinkHover {
    url: SharedString,
    item: Option<ItemId>,
    _subs: Vec<Subscription>,
}

impl LinkHover {
    pub fn view(url: &SharedString, cx: &mut App) -> AnyView {
        let url = url.clone();
        cx.new(|cx| {
            let item = match links::hn_route(&url) {
                Some(Route::Item(id)) => Some(id),
                _ => None,
            };
            if let Some(id) = item {
                AppState::items(cx).update(cx, |store, cx| store.ensure(vec![id], cx));
            }
            let subs = vec![
                cx.subscribe(&AppState::previews(cx), |_, _, _: &Changed<String>, cx| cx.notify()),
                cx.subscribe(&AppState::items(cx), move |_, _, changed: &Changed<ItemId>, cx| {
                    if item.is_some_and(|id| changed.0.contains(&id)) {
                        cx.notify();
                    }
                }),
            ];
            Self { url, item, _subs: subs }
        })
        .into()
    }

    fn key(&self) -> String {
        let mut hasher = DefaultHasher::new();
        self.url.hash(&mut hasher);
        format!("link-hover-{:x}", hasher.finish())
    }
}

impl Render for LinkHover {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let body: AnyElement = match self.item.and_then(|id| AppState::items(cx).read(cx).get(id).cloned()) {
            Some(item) => PostCard::new(&self.key(), item).density(Density::Compact).no_divider().into_any_element(),
            None => {
                let domain = url::Url::parse(&self.url).ok().and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string()));
                LinkPreview::new(self.key(), &self.url, domain).tile().into_any_element()
            }
        };
        div().w(px(WIDTH)).rounded(px(18.)).overflow_hidden().bg(p.surface).border_1().border_color(p.border).shadow(gradient::elevation(&p)).child(body)
    }
}

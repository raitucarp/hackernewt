//! The post card shared by stories and comments, laid out like modern
//! social feeds: avatar column, then header, title, body, link preview and
//! an action bar. Clicking the card opens its thread.

mod actions;
mod builder;
pub(crate) mod header;
mod title;

use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{App, SharedString, Window, div, px};
use hn_api::{Item, ItemKind};

use crate::state::{AppState, Route, account, follows};
use crate::theme::{Palette, gradient};
use crate::ui::avatar::UserAvatar;
use crate::ui::item_menu;
use crate::ui::link_preview::LinkPreview;
use crate::ui::rich_text::RichText;
use crate::ui::user_name::UserName;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Density {
    /// Full feed card with link preview.
    Feed,
    /// Smaller avatar and text, used in masonry and the live feed.
    Compact,
    /// The focused item of a thread: nothing clamped.
    Focus,
}

#[derive(IntoElement)]
pub struct PostCard {
    item: Item,
    key: SharedString,
    density: Density,
    reply_to: Option<String>,
    framed: bool,
    divider: bool,
    full: bool,
    connector: bool,
    follows: bool,
    selected: bool,
    preview: bool,
    fresh: bool,
}

impl PostCard {
    /// `scope` keeps element ids unique when an item appears in several places.
    pub fn new(scope: &str, item: Item) -> Self {
        let key = format!("{scope}-{}", item.id).into();
        let (framed, divider, full, connector, follows, selected, preview, fresh) = (false, true, false, false, false, false, true, false);
        Self { item, key, density: Density::Feed, reply_to: None, framed, divider, full, connector, follows, selected, preview, fresh }
    }

    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    pub fn reply_to(mut self, author: Option<String>) -> Self {
        self.reply_to = author;
        self
    }

    /// No bottom hairline (the caller draws its own separator).
    pub fn no_divider(mut self) -> Self {
        self.divider = false;
        self
    }

    /// Never clamp the body: the card grows to fit its text.
    pub fn full_text(mut self) -> Self {
        self.full = true;
        self
    }

    /// Draw a thread line under the avatar, down to the next post in a chain.
    pub fn connector(mut self, on: bool) -> Self {
        self.connector = on;
        self
    }

    /// Sits right under a post with a connector: tighter top edge.
    pub fn follows(mut self, on: bool) -> Self {
        self.follows = on;
        self
    }

    /// Keyboard selection: tinted background and an accent edge.
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }

    /// Leave the link preview out (the caller shows it elsewhere).
    pub fn no_preview(mut self) -> Self {
        self.preview = false;
        self
    }

    /// Mark it **New** (a post you haven't seen from someone you follow).
    pub fn fresh(mut self, on: bool) -> Self {
        self.fresh = on;
        self
    }

    /// Draw as a standalone rounded card instead of a flat feed row.
    pub fn framed(mut self) -> Self {
        self.framed = true;
        self
    }
}

impl RenderOnce for PostCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = *Palette::get(cx);
        let item = self.item;
        let compact = self.density == Density::Compact;
        let avatar_px = if compact { 32. } else { 42. };
        let id = item.id;
        let watch = crate::state::watching::can_watch(&item).then(|| crate::state::watching::watching(id, cx));
        let for_menu = item.clone();
        let marks = header::Marks { followed: follows::follows(item.author(), cx), fresh: self.fresh, highlight: crate::state::filters::highlight(&item, cx) };
        let edge = marks.highlight.is_some();
        let title = item.title.clone().filter(|t| !t.is_empty());
        let clamp = match self.density {
            _ if self.full => None,
            Density::Focus => None,
            Density::Compact => Some(5),
            Density::Feed => Some(7),
        };
        let content = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(header::header(&item, &self.key, marks, &p))
            .when_some(self.reply_to, |el, author| {
                el.child(
                    div()
                        .text_sm()
                        .text_color(p.muted)
                        .flex()
                        .gap(px(4.))
                        .child("Replying to")
                        .child(UserName::new(format!("{}-to", self.key), author.clone()).label(format!("@{author}")).color(p.ember)),
                )
            })
            .when_some(title, |el, text| el.child(title::title(&item, text, self.density, &p, cx)))
            .when_some(item.text.clone().filter(|t| !t.is_empty()), |el, text| el.child(RichText::new(format!("{}-body", self.key), &text).clamp(clamp)))
            .when(item.kind != ItemKind::Comment && !compact && self.preview && crate::state::prefs::get(cx).link_previews, |el| match &item.url {
                Some(url) => el.child(LinkPreview::new(format!("{}-preview", self.key), url, item.domain()).visiting(item.clone())),
                None => el,
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(actions::action_bar(&item, &self.key, account::user(cx).is_some(), account::voted(id, cx), crate::state::collections::contains(id, cx), watch, &p))
                    .child(div().flex_1())
                    .children(crate::ui::trend::mini(&item, &self.key, cx)),
            );
        div()
            .id(SharedString::from(format!("{}-card", self.key)))
            .flex()
            .gap(px(12.))
            .px(px(if compact { 12. } else { 16. }))
            .py(px(if compact { 10. } else { 14. }))
            .when(self.connector, |el| el.pb(px(2.)))
            .when(self.follows, |el| el.pt(px(4.)))
            .cursor_pointer()
            .map(|el| {
                if self.framed {
                    el.rounded(px(16.)).border_1().border_color(p.border).bg(gradient::panel(&p, 160.))
                } else if self.divider {
                    el.border_b_1().border_color(p.hairline)
                } else {
                    el
                }
            })
            .when(edge, |el| el.relative().child(header::highlight_edge(&p)))
            .when(self.selected, |el| el.bg(gradient::with_alpha(p.ember, 0.07)).rounded(px(14.)).border_1().border_color(gradient::with_alpha(p.ember, 0.45)))
            .hover(|el| el.bg(p.surface_hover))
            .on_click(move |_, _, cx| AppState::go(Route::Item(id), cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(4.))
                    .child(UserAvatar::new(&self.key, item.author().to_string()).size(avatar_px))
                    .when(self.connector, |el| el.child(div().w(px(2.)).flex_1().rounded_full().bg(gradient::with_alpha(p.muted, 0.35)))),
            )
            .child(content)
            .context_menu(move |menu, window, cx| item_menu::for_item(menu, &for_menu, window, cx))
    }
}

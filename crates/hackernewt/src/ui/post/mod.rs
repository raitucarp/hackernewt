//! The post card shared by stories and comments, laid out like modern
//! social feeds: avatar column, then header, title, body, link preview and
//! an action bar. Clicking the card opens its thread.

mod actions;
mod builder;
pub(crate) mod header;
pub mod heated;
mod media;
mod muted;
mod reply_to;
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
use crate::ui::reach::Reach as _;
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
    seen: bool,
    op: bool,
}

impl PostCard {
    /// `scope` keeps element ids unique when an item appears in several places.
    pub fn new(scope: &str, item: Item) -> Self {
        let key = format!("{scope}-{}", item.id).into();
        let (framed, divider, full, connector, follows, selected, preview, fresh) = (false, true, false, false, false, false, true, false);
        Self { item, key, density: Density::Feed, reply_to: None, framed, divider, full, connector, follows, selected, preview, fresh, seen: false, op: false }
    }
}

impl RenderOnce for PostCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = *Palette::get(cx);
        // Points count a vote cast here before Hacker News's count does.
        let item = Item { score: account::score(&self.item, cx), ..self.item };
        if let Some(why) = crate::state::filters::muted_comment(&item, cx) {
            return muted::line(&item, &self.key, why, &p);
        }
        if let Some(root) = crate::state::muted_chains::root_of(&item, cx).filter(|r| !crate::state::filters::revealed(*r, cx)) {
            return if root == item.id {
                muted::chain_line(&item, &self.key, &p)
            } else {
                gpui_kit::div().into_any_element()
            };
        }
        if self.seen && crate::state::prefs::get(cx).fold_read && !crate::state::filters::revealed(item.id, cx) {
            return muted::read_line(&item, &self.key, &p);
        }
        if crate::state::prefs::get(cx).fold_short && muted::short(&item) && !crate::state::filters::revealed(item.id, cx) {
            return muted::short_line(&item, &self.key, &p);
        }
        let fold = crate::state::fold_words::matches(&item, cx).or_else(|| crate::state::fold_here::matches(&item, cx));
        if let Some(word) = fold.filter(|_| !crate::state::filters::revealed(item.id, cx)) {
            return muted::word_line(&item, &self.key, &word, &p);
        }
        let compact = self.density == Density::Compact;
        let avatar_px = if compact { 32. } else { 42. };
        let id = item.id;
        let watch = crate::state::watching::can_watch(&item).then(|| crate::state::watching::watching(id, cx));
        let for_menu = item.clone();
        let marks = header::Marks {
            followed: follows::follows(item.author(), cx),
            fresh: self.fresh,
            highlight: crate::state::filters::highlight(&item, cx),
            op: self.op,
            edited: crate::state::edits::get(item.id, cx).is_some(),
            here: crate::state::were_here::is(item.id, cx),
            reading: crate::state::reading_time::article(&item, cx),
            typical: crate::state::reading_time::typical(&item, cx),
        };
        let edge = marks.highlight.is_some();
        let title = item.title.clone().filter(|t| !t.is_empty());
        let clamp = match self.density {
            _ if self.full => None,
            Density::Focus => None,
            Density::Compact => Some(5),
            Density::Feed => Some(7),
        };
        let pictures =
            (item.kind == ItemKind::Comment && (self.full || !compact) && crate::state::prefs::get(cx).comment_media).then(|| media::strip(&item, &self.key, &p, cx)).flatten();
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
                        .child(reply_to::words(&self.key, item.parent, &p))
                        .child(UserName::new(format!("{}-to", self.key), author.clone()).label(format!("@{author}")).color(p.ember)),
                )
            })
            .when_some(title, |el, text| el.child(title::title(&item, text, self.density, &p, cx)))
            .when_some(item.text.clone().filter(|t| !t.is_empty()), |el, text| el.child(RichText::new(format!("{}-body", self.key), &text).clamp(clamp)))
            .children(pictures)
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
            .reach("Open thread", &p)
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
            .when(self.selected, |el| el.child(crate::ui::key_menu::mark(id)))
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
            .into_any_element()
    }
}

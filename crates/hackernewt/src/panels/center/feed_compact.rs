//! Compact feeds: one line per story (rank, title, site, then points,
//! comments, author and age) instead of a card with its conversation, to
//! scan many stories at once. A switch in the feed's header turns it on;
//! the choice is remembered. Stories you've read show dimmed. Resting on
//! a title shows the story's preview: its page's description and picture,
//! or for a text post, the post itself (see `ui::link_hover`).

use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px};
use hn_api::Item;

use crate::state::{AppState, Route, prefs, reading};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::reach::Reach as _;
use crate::ui::user_name::UserName;
use crate::util::format;

/// The header switch.
pub(super) fn switch(p: &Palette, cx: &App) -> AnyElement {
    let on = prefs::get(cx).compact_feed;
    super::feed_read::toggle("feed-compact", "Compact".into(), AppIcon::Type, on, p, |cx| prefs::update(cx, |prefs| prefs.compact_feed = !prefs.compact_feed))
}

/// The counts under a compact title; the poster and age follow them.
fn facts(story: &Item) -> String {
    format!(
        "{} {} · {} {}",
        format::compact(story.score),
        format::noun(story.score.max(0) as usize, "point", "points"),
        format::compact(story.descendants),
        format::noun(story.descendants.max(0) as usize, "comment", "comments"),
    )
}

/// What resting on a title previews: the story's page, or for a post with
/// no link, the post itself.
fn peek_url(story: &Item) -> SharedString {
    match story.url.as_deref().filter(|u| u.starts_with("http")) {
        Some(url) => url.to_string().into(),
        None => format!("https://news.ycombinator.com/item?id={}", story.id).into(),
    }
}

/// One story's line; `rank` counts from 1 across pages.
pub(super) fn line(story: &Item, rank: usize, selected: bool, p: &Palette, cx: &App) -> AnyElement {
    let id = story.id;
    let read = reading::mark(id, cx).is_some();
    let peek = peek_url(story);
    let for_menu = story.clone();
    let title = div()
        .flex()
        .items_baseline()
        .gap(px(8.))
        .min_w_0()
        .child(
            div()
                .id(SharedString::from(format!("line-title-{id}")))
                .min_w_0()
                .truncate()
                .text_base()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(if read { p.muted } else { p.text })
                .tooltip(move |_, cx| crate::ui::link_hover::LinkHover::view(&peek, cx))
                .child(story.title().to_string()),
        )
        .children(story.domain().map(|d| crate::ui::domain::link(format!("line-domain-{id}"), d, p).flex_none().text_xs().text_color(p.subtle)))
        .children(crate::ui::post::heated::tag(story, &SharedString::from(format!("line-{id}"))));
    div()
        .id(SharedString::from(format!("feed-line-{id}")))
        .flex()
        .items_center()
        .gap(px(12.))
        .mx(px(12.))
        .px(px(12.))
        .py(px(8.))
        .rounded(px(10.))
        .border_1()
        .border_color(if selected { p.ember } else { gpui_kit::transparent_black() })
        .cursor_pointer()
        .reach(story.title.clone().unwrap_or_default(), p)
        .hover(|el| el.bg(p.surface_hover))
        .on_click(move |_, _, cx| AppState::go(Route::Item(id), cx))
        .when(selected, |el| el.child(crate::ui::key_menu::mark(id)))
        .context_menu(move |menu, window, cx| crate::ui::item_menu::for_item(menu, &for_menu, window, cx))
        .child(div().w(px(28.)).flex_none().text_right().text_sm().text_color(p.subtle).child(rank.to_string()))
        .child(
            div().flex_1().min_w_0().flex().flex_col().gap(px(2.)).child(title).child(
                div()
                    .flex()
                    .gap(px(4.))
                    .text_xs()
                    .text_color(p.muted)
                    .child(facts(story))
                    .child("·")
                    .child(UserName::new(format!("line-{id}"), story.author().to_string()).color(p.muted))
                    .child("·")
                    .child(crate::ui::ago::ago(SharedString::from(format!("line-time-{id}")), story.time)),
            ),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    #[test]
    fn facts_count_and_credit() {
        let story = hn_api::Item { by: Some("pg".into()), score: 1, descendants: 12, time: 0, ..Default::default() };
        assert_eq!(super::facts(&story), "1 point · 12 comments");
        let link = hn_api::Item { id: 7, url: Some("https://a.example/x".into()), ..Default::default() };
        assert_eq!(super::peek_url(&link).as_ref(), "https://a.example/x");
        assert_eq!(super::peek_url(&story).as_ref(), "https://news.ycombinator.com/item?id=0");
    }
}

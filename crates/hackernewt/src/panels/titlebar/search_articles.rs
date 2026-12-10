//! "In articles you kept" under the search results: kept articles (of saved
//! stories and the morning download) holding every word searched for, each
//! with the passage that matched. A click opens the story in reading mode,
//! where its article reads offline.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, div, px};
use hn_api::ItemId;

use super::super::search::SearchBox;
use crate::state::{AppState, Route, article_search, articles, prefs};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::marked::{marked, words};

/// Open `story` with its article showing.
fn open(story: ItemId, url: &str, cx: &mut App) {
    prefs::update(cx, |p| p.reader = true);
    articles::ensure(url, true, cx);
    AppState::go(Route::Item(story), cx);
}

pub(super) fn section(query: &str, p: &Palette, cx: &mut Context<SearchBox>) -> Option<AnyElement> {
    let hits = article_search::hits(query, cx);
    if hits.is_empty() {
        return None;
    }
    let looked = words(query);
    let heading = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(14.))
        .pt(px(12.))
        .pb(px(6.))
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(p.subtle)
        .child(glyph(AppIcon::News, 12., p.lagoon))
        .child("IN ARTICLES YOU KEPT")
        .child(div().font_weight(gpui_kit::FontWeight::NORMAL).child(hits.len().to_string()));
    let rows = hits.into_iter().enumerate().map(|(ix, hit)| {
        let (story, url) = (hit.story, hit.url.clone());
        div()
            .id(("article-hit", ix))
            .flex()
            .gap(px(12.))
            .px(px(14.))
            .py(px(10.))
            .border_b_1()
            .border_color(p.hairline)
            .cursor_pointer()
            .hover(|el| el.bg(p.surface_hover))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.remember(cx);
                this.close(cx);
                open(story, &url, cx);
            }))
            .child(div().size(px(32.)).flex_none().flex().items_center().justify_center().rounded(px(10.)).bg(gradient::with_alpha(p.lagoon, 0.16)).child(glyph(
                AppIcon::News,
                15.,
                p.lagoon,
            )))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).truncate().child(marked(&hit.title, &looked, p)))
                    .child(div().text_xs().text_color(p.muted).child(marked(&hit.snippet, &looked, p)))
                    .when(!hit.site.is_empty(), |el| el.child(div().text_xs().text_color(p.subtle).child(hit.site.clone()))),
            )
            .into_any_element()
    });
    Some(div().flex().flex_col().child(heading).children(rows).into_any_element())
}

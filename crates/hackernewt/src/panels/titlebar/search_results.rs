//! The search dropdown: a header (see `search_header`), the result rows (one
//! highlighted when picked with the arrow keys), matches inside the
//! articles you kept (see `search_articles`) and the key hints.

#[path = "search_articles.rs"]
mod search_articles;

use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, StyledText, div, px};
use hn_api::algolia::SearchHit;

use super::search::SearchBox;
use crate::theme::{Palette, gradient};
use crate::ui::chip::{Chip, Tone};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::key_hints;
use crate::ui::user_name::UserName;
use crate::util::{format, html, time};

pub fn render(search: &SearchBox, cx: &mut Context<SearchBox>) -> AnyElement {
    let p = *Palette::get(cx);
    let Some(results) = &search.results else { return div().into_any_element() };
    let header = super::search_header::render(search, results, &p, cx);
    let rows: Vec<AnyElement> = if results.hits.is_empty() {
        vec![div().p(px(18.)).text_sm().text_color(p.muted).child("No matches. Try other words.").into_any_element()]
    } else {
        results
            .hits
            .iter()
            .enumerate()
            .map(|(ix, hit)| {
                let (title, headed) = if search.choices.threads { super::search_group::heading(&results.hits, ix) } else { (None, false) };
                let row = row(ix, hit, search.selected == Some(ix), headed, &results.query, &p, cx);
                match title {
                    Some((text, size)) => div().child(super::search_group::title(text, size, &p)).child(row).into_any_element(),
                    None => row,
                }
            })
            .collect()
    };
    let list = div()
        .id("search-rows")
        .max_h(px(520.))
        .overflow_y_scroll()
        .track_scroll(&search.rows_scroll)
        .children(rows)
        .children(super::search_more::row(search, results, &p, cx))
        .children(search_articles::section(&results.query, &p, cx))
        // Last: the scrollbar is a child too, and the arrow keys scroll to a
        // row by its place among the children.
        .vertical_scrollbar(&search.rows_scroll);
    let hints = (!results.hits.is_empty()).then(|| key_hints::bar(&p));
    div().flex().flex_col().child(header).children(super::search_since::row(search, &p, cx)).child(list).children(hints).into_any_element()
}

fn marked(text: &str, query: &str, p: &Palette) -> StyledText {
    crate::ui::marked::marked(text, &crate::ui::marked::words(query), p)
}

/// One hit; `headed` when a thread heading above names its story.
fn row(ix: usize, hit: &SearchHit, selected: bool, headed: bool, query: &str, p: &Palette, cx: &mut Context<SearchBox>) -> AnyElement {
    let is_comment = hit.is_comment();
    let title = hit.title.clone().unwrap_or_default();
    let body = hit.body().map(|b| html::excerpt(b, 220)).unwrap_or_default();
    let author = hit.author.clone().unwrap_or_default();
    let meta = format!("· {}{}", time::ago(hit.created_at_i), hit.points.map(|n| format!(" · {} points", format::compact(n))).unwrap_or_default());
    div()
        .id(("hit", ix))
        .flex()
        .gap(px(12.))
        .px(px(14.))
        .py(px(10.))
        .border_b_1()
        .border_color(p.hairline)
        .cursor_pointer()
        .hover(|el| el.bg(p.surface_hover))
        .when(selected, |el| el.bg(gradient::with_alpha(p.ember, 0.12)))
        .on_click(cx.listener(move |this, _, _, cx| this.open_hit(ix, cx)))
        .child(div().size(px(32.)).flex_none().flex().items_center().justify_center().rounded(px(10.)).bg(gradient::accent_soft(p, 135., 0.18)).child(glyph(
            if is_comment { AppIcon::Comment } else { AppIcon::NavTop },
            15.,
            p.ember,
        )))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    div()
                        .flex()
                        .gap(px(6.))
                        .items_center()
                        .child(Chip::new(if is_comment { "Comment" } else { "Story" }, if is_comment { Tone::Lagoon } else { Tone::Ember }))
                        .child(div().flex().gap(px(4.)).text_xs().text_color(p.subtle).child(UserName::new(format!("hit-{ix}"), author).color(p.subtle)).child(meta)),
                )
                .when(is_comment, |el| {
                    el.when(!headed, |el| el.child(div().text_xs().text_color(p.muted).truncate().child(format!("on “{}”", hit.display_title()))))
                        .child(div().text_sm().text_color(p.text).child(marked(&body, query, p)))
                })
                .when(!is_comment, |el| {
                    el.child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(marked(&title, query, p)))
                        .when(!body.is_empty(), |el| el.child(div().text_xs().text_color(p.muted).child(body.clone())))
                }),
        )
        .into_any_element()
}

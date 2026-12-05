//! The search dropdown: a header with sort tabs and the result rows.

use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, HighlightStyle, SharedString, StyledText, div, px};
use hn_api::algolia::{SearchHit, SearchSort};

use super::search::SearchBox;
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::chip::{Chip, Tone};
use crate::ui::icons::{AppIcon, glyph};
use crate::util::{format, html, time};

pub fn render(search: &SearchBox, cx: &mut Context<SearchBox>) -> AnyElement {
    let p = *Palette::get(cx);
    let Some(results) = &search.results else { return div().into_any_element() };
    let header = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(14.))
        .py(px(10.))
        .border_b_1()
        .border_color(p.hairline)
        .child(div().flex_1().text_xs().text_color(p.muted).child(format!("{} results · {} ms", format::compact(results.total as i64), results.processing_ms)))
        .child(tab("Top", SearchSort::Relevance, search.sort, &p, cx))
        .child(tab("Latest", SearchSort::Date, search.sort, &p, cx));
    let rows: Vec<AnyElement> = if results.hits.is_empty() {
        vec![div().p(px(18.)).text_sm().text_color(p.muted).child("No matches. Try other words.").into_any_element()]
    } else {
        results.hits.iter().enumerate().map(|(ix, hit)| row(ix, hit, &results.query, &p, cx)).collect()
    };
    div().flex().flex_col().child(header).child(div().id("search-rows").max_h(px(520.)).overflow_y_scrollbar().children(rows)).into_any_element()
}

fn tab(label: &'static str, sort: SearchSort, current: SearchSort, p: &Palette, cx: &mut Context<SearchBox>) -> impl IntoElement {
    let active = sort == current;
    div()
        .id(label)
        .px(px(10.))
        .py(px(3.))
        .rounded_full()
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .cursor_pointer()
        .map(|el| {
            if active {
                el.bg(gradient::accent(p, 90.)).text_color(p.on_accent)
            } else {
                el.text_color(p.muted).hover(|el| el.bg(p.surface_hover))
            }
        })
        .on_click(cx.listener(move |this, _, _, cx| this.set_sort(sort, cx)))
        .child(label)
}

/// `text` with every query word drawn bold in the accent colour.
fn marked(text: &str, query: &str, p: &Palette) -> StyledText {
    let lower = text.to_ascii_lowercase();
    let mut ranges: Vec<std::ops::Range<usize>> = Vec::new();
    for word in query.split_whitespace().map(str::to_ascii_lowercase).filter(|w| w.len() > 1) {
        let mut from = 0;
        while let Some(pos) = lower[from..].find(&word) {
            let start = from + pos;
            ranges.push(start..start + word.len());
            from = start + word.len();
        }
    }
    ranges.sort_by_key(|r| r.start);
    ranges.dedup_by(|b, a| b.start < a.end);
    let style = HighlightStyle { color: Some(p.ember), font_weight: Some(gpui_kit::FontWeight::BOLD), ..Default::default() };
    let highlights = ranges.into_iter().filter(|r| text.is_char_boundary(r.start) && text.is_char_boundary(r.end)).map(|r| (r, style));
    StyledText::new(SharedString::from(text.to_string())).with_highlights(highlights)
}

fn row(ix: usize, hit: &SearchHit, query: &str, p: &Palette, cx: &mut Context<SearchBox>) -> AnyElement {
    let id = hit.id();
    let is_comment = hit.is_comment();
    let title = hit.title.clone().unwrap_or_default();
    let body = hit.body().map(|b| html::excerpt(b, 220)).unwrap_or_default();
    let meta = format!(
        "{} · {}{}",
        hit.author.clone().unwrap_or_default(),
        time::ago(hit.created_at_i),
        hit.points.map(|n| format!(" · {} points", format::compact(n))).unwrap_or_default()
    );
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
        .on_click(cx.listener(move |this, _, _, cx| {
            if let Some(id) = id {
                this.close(cx);
                AppState::go(Route::Item(id), cx);
            }
        }))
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
                        .child(div().text_xs().text_color(p.subtle).child(meta)),
                )
                .when(is_comment, |el| {
                    el.child(div().text_xs().text_color(p.muted).truncate().child(format!("on “{}”", hit.display_title())))
                        .child(div().text_sm().text_color(p.text).child(marked(&body, query, p)))
                })
                .when(!is_comment, |el| {
                    el.child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(marked(&title, query, p)))
                        .when(!body.is_empty(), |el| el.child(div().text_xs().text_color(p.muted).child(body.clone())))
                }),
        )
        .into_any_element()
}

//! The search dropdown's header: how many matched, then what to look in
//! (All, Stories, Comments) and in what order (Top, Latest).

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};
use hn_api::algolia::{SearchResponse, SearchSort, SearchTag};

use super::search::SearchBox;
use crate::theme::{Palette, gradient};
use crate::util::format;

/// What a search looks in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SearchKind {
    #[default]
    All,
    Stories,
    Comments,
}

impl SearchKind {
    /// The search tags for this kind (any of them matches).
    pub fn tags(self) -> &'static [SearchTag] {
        match self {
            Self::All => &[SearchTag::Story, SearchTag::Comment],
            Self::Stories => &[SearchTag::Story],
            Self::Comments => &[SearchTag::Comment],
        }
    }
}

pub fn render(search: &SearchBox, results: &SearchResponse, p: &Palette, cx: &mut Context<SearchBox>) -> AnyElement {
    let kind =
        |id, label, kind: SearchKind, cx: &mut Context<SearchBox>| tab(id, label, search.kind == kind, p).on_click(cx.listener(move |this, _, _, cx| this.set_kind(kind, cx)));
    let sort =
        |id, label, sort: SearchSort, cx: &mut Context<SearchBox>| tab(id, label, search.sort == sort, p).on_click(cx.listener(move |this, _, _, cx| this.set_sort(sort, cx)));
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .px(px(14.))
        .py(px(10.))
        .border_b_1()
        .border_color(p.hairline)
        .children(super::search_words::chip(search, p, cx))
        .child(div().flex_1().min_w_0().truncate().text_xs().text_color(p.muted).child(format!("{} results · {} ms", format::compact(results.total as i64), results.processing_ms)))
        .child(kind("search-kind-all", "All", SearchKind::All, cx))
        .child(kind("search-kind-stories", "Stories", SearchKind::Stories, cx))
        .child(kind("search-kind-comments", "Comments", SearchKind::Comments, cx))
        .child(div().mx(px(6.)).w(px(1.)).h(px(16.)).bg(p.hairline))
        .child(sort("search-sort-top", "Top", SearchSort::Relevance, cx))
        .child(sort("search-sort-latest", "Latest", SearchSort::Date, cx))
        .into_any_element()
}

fn tab(id: &'static str, label: &'static str, active: bool, p: &Palette) -> gpui_kit::Stateful<gpui_kit::Div> {
    div()
        .id(id)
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
        .child(label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_pick_their_tags() {
        assert_eq!(SearchKind::default(), SearchKind::All);
        assert_eq!(SearchKind::All.tags(), &[SearchTag::Story, SearchTag::Comment]);
        assert_eq!(SearchKind::Stories.tags(), &[SearchTag::Story]);
        assert_eq!(SearchKind::Comments.tags(), &[SearchTag::Comment]);
    }
}

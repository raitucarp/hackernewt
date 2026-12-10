//! The search dropdown's header: how many matched, then what to look in
//! (All, Stories, Comments), in what order (Top, Latest) and how far back
//! (see `search_since`).

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, Stateful, div, px};
use hn_api::algolia::{SearchResponse, SearchSort, SearchTag};

use super::search::SearchBox;
use super::search_since::Since;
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

/// The choices that shape a search besides its words. They stay for the
/// next search until HackerNewt closes.
#[derive(Debug, Default)]
pub struct Choices {
    pub sort: SearchSort,
    pub kind: SearchKind,
    pub since: Since,
    /// The row of times is open under the header.
    pub picking: bool,
    /// Hits of one thread together (see `search_group`).
    pub threads: bool,
}

impl SearchBox {
    /// Change a choice, close the row of times, and search again.
    pub(super) fn choose(&mut self, change: impl FnOnce(&mut Choices), cx: &mut Context<Self>) {
        change(&mut self.choices);
        self.choices.picking = false;
        self.schedule(cx);
    }
}

pub fn render(search: &SearchBox, results: &SearchResponse, p: &Palette, cx: &mut Context<SearchBox>) -> AnyElement {
    let (now, choices) = (&search.choices, cx.entity());
    let kind = |id, label, kind: SearchKind| {
        let choices = choices.clone();
        tab(id, label, now.kind == kind, p).on_click(move |_, _, cx| choices.update(cx, |this, cx| this.choose(|c| c.kind = kind, cx)))
    };
    let sort = |id, label, sort: SearchSort| {
        let choices = choices.clone();
        tab(id, label, now.sort == sort, p).on_click(move |_, _, cx| choices.update(cx, |this, cx| this.choose(|c| c.sort = sort, cx)))
    };
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .px(px(14.))
        .py(px(10.))
        .border_b_1()
        .border_color(p.hairline)
        .children(super::search_words::chip(search, p, cx))
        .child(div().flex_1().min_w_0().truncate().text_xs().text_color(p.muted).child(if search.local {
            super::search_local::count(results.total)
        } else {
            format!("{} results · {} ms", format::compact(results.total as i64), results.processing_ms)
        }))
        .child(super::search_pin::toggle(search, p, cx))
        .child(super::search_group::toggle(search, p, cx))
        .child(kind("search-kind-all", "All", SearchKind::All))
        .child(kind("search-kind-stories", "Stories", SearchKind::Stories))
        .child(kind("search-kind-comments", "Comments", SearchKind::Comments))
        .child(div().mx(px(6.)).w(px(1.)).h(px(16.)).bg(p.hairline))
        .child(sort("search-sort-top", "Top", SearchSort::Relevance))
        .child(sort("search-sort-latest", "Latest", SearchSort::Date))
        .child(div().mx(px(6.)).w(px(1.)).h(px(16.)).bg(p.hairline))
        .child(super::search_since::button(search, p, cx))
        .into_any_element()
}

pub(super) fn tab(id: &'static str, label: &'static str, active: bool, p: &Palette) -> Stateful<Div> {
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

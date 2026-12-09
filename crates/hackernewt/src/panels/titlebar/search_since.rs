//! Search by date: a button in the results' header opens a row of choices
//! under it (Any time, Past day, week, month or year). Picking one searches
//! again for posts made since then.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, div, px};

use super::search::SearchBox;
use super::search_header::tab;
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};

/// How far back a search looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Since {
    #[default]
    Any,
    Day,
    Week,
    Month,
    Year,
}

impl Since {
    const ALL: [Since; 5] = [Since::Any, Since::Day, Since::Week, Since::Month, Since::Year];

    pub fn label(self) -> &'static str {
        match self {
            Since::Any => "Any time",
            Since::Day => "Past day",
            Since::Week => "Past week",
            Since::Month => "Past month",
            Since::Year => "Past year",
        }
    }

    /// How many seconds back, or `None` for any time.
    pub fn secs(self) -> Option<i64> {
        const DAY: i64 = 86_400;
        match self {
            Since::Any => None,
            Since::Day => Some(DAY),
            Since::Week => Some(7 * DAY),
            Since::Month => Some(30 * DAY),
            Since::Year => Some(365 * DAY),
        }
    }

    fn id(self) -> &'static str {
        match self {
            Since::Any => "search-since-any",
            Since::Day => "search-since-day",
            Since::Week => "search-since-week",
            Since::Month => "search-since-month",
            Since::Year => "search-since-year",
        }
    }
}

/// The header button: the time picked, opening the row of choices.
pub(super) fn button(search: &SearchBox, p: &Palette, cx: &mut Context<SearchBox>) -> AnyElement {
    let since = search.choices.since;
    let lit = since != Since::Any || search.choices.picking;
    div()
        .id("search-since")
        .flex()
        .flex_none()
        .items_center()
        .gap(px(5.))
        .px(px(9.))
        .py(px(3.))
        .rounded_full()
        .border_1()
        .border_color(if lit { p.ember } else { p.border })
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(if lit { p.text } else { p.muted })
        .cursor_pointer()
        .hover(|el| el.bg(p.surface_hover))
        .on_click(cx.listener(|this, _, _, cx| {
            this.choices.picking = !this.choices.picking;
            cx.notify();
        }))
        .child(glyph(AppIcon::Calendar, 12., if lit { p.ember } else { p.muted }))
        .child(SharedString::from(since.label()))
        .into_any_element()
}

/// The row of choices under the header, while open.
pub(super) fn row(search: &SearchBox, p: &Palette, cx: &mut Context<SearchBox>) -> Option<AnyElement> {
    if !search.choices.picking {
        return None;
    }
    let choices = Since::ALL.map(|since| {
        tab(since.id(), since.label(), search.choices.since == since, p).on_click(cx.listener(move |this, _, _, cx| this.choose(|choices| choices.since = since, cx)))
    });
    let row = div().flex().items_center().gap(px(4.)).px(px(14.)).py(px(8.)).border_b_1().border_color(p.hairline).bg(p.surface_sunken).children(choices);
    Some(row.into_any_element())
}

#[cfg(test)]
mod tests {
    use super::Since;

    #[test]
    fn times_go_back_further_each_step() {
        assert_eq!(Since::default(), Since::Any);
        assert_eq!(Since::Any.secs(), None);
        let secs: Vec<i64> = Since::ALL[1..].iter().filter_map(|s| s.secs()).collect();
        assert!(secs.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(Since::Week.label(), "Past week");
    }
}

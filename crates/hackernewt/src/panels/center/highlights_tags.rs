//! Highlight tags on the Highlights page: a row of the tags in use, most
//! used first, each with its count; clicking one shows only its passages,
//! clicking it again (or All) shows every one. On a card, its tags, and
//! Tags… to change them.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, Window, div, px};

use super::HighlightsView;
use crate::state::highlights::{self, Highlight};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

fn chip(id: SharedString, label: String, on: bool, p: &Palette) -> gpui_kit::Stateful<gpui_kit::Div> {
    div()
        .id(id)
        .px(px(10.))
        .h(px(24.))
        .flex()
        .items_center()
        .gap(px(5.))
        .rounded_full()
        .text_xs()
        .font_weight(gpui_kit::FontWeight::MEDIUM)
        .cursor_pointer()
        .reach(label.clone(), p)
        .map(|el| {
            if on {
                el.bg(gradient::accent(p, 90.)).text_color(p.on_accent)
            } else {
                el.bg(p.surface_hover).border_1().border_color(p.border).text_color(p.muted)
            }
        })
        .hover(|el| el.opacity(0.85))
        .child(label)
}

/// "All · sync 4 · ci 1", over the list, when any passage has a tag.
pub fn bar(view: &HighlightsView, all: &[Highlight], p: &Palette, cx: &mut Context<HighlightsView>) -> Option<AnyElement> {
    let counts = highlights::tag_counts(all);
    if counts.is_empty() {
        return None;
    }
    let all_chip = chip("hl-tag-all".into(), "All".into(), view.tag.is_none(), p).on_click(cx.listener(|this, _, _, cx| {
        this.tag = None;
        cx.notify();
    }));
    let tags = counts.into_iter().map(|(tag, n)| {
        let on = view.tag.as_deref() == Some(tag.as_str());
        let pick = tag.clone();
        chip(SharedString::from(format!("hl-tag-{tag}")), format!("#{tag} {n}"), on, p).on_click(cx.listener(move |this, _, _, cx| {
            this.tag = if this.tag.as_deref() == Some(pick.as_str()) { None } else { Some(pick.clone()) };
            crate::state::recent_tags::note(crate::state::recent_tags::On::Highlights, &pick, cx);
            cx.notify();
        }))
    });
    Some(div().flex().flex_wrap().items_center().gap(px(6.)).child(glyph(AppIcon::Tag, 13., p.subtle)).child(all_chip).children(tags).into_any_element())
}

/// Whether `h` is shown under the chosen tag.
pub fn fits(h: &Highlight, tag: Option<&str>) -> bool {
    tag.is_none_or(|t| h.tags.iter().any(|mine| mine == t))
}

/// The card's tags, as small labels.
pub fn labels(h: &Highlight, p: &Palette) -> impl IntoElement {
    div()
        .flex()
        .gap(px(4.))
        .children(h.tags.iter().map(|t| div().px(px(6.)).rounded(px(6.)).bg(gradient::with_alpha(p.lagoon, 0.12)).text_xs().text_color(p.lagoon).child(format!("#{t}"))))
}

/// Tags…: ask for the passage's tags, comma-separated.
pub fn edit(h: &Highlight, window: &mut Window, cx: &mut App) {
    let id = h.id;
    let now = h.tags.join(", ");
    crate::ui::name_prompt::ask(
        "Tags for this passage",
        &now,
        "Comma-separated, like sync, ideas",
        "Save tags",
        move |text, _, cx| highlights::set_tags(id, &text, cx),
        window,
        cx,
    );
}

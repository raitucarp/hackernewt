//! The Revisit card at the top of the Highlights page (see
//! `state::revisit`): one older passage, who wrote it and when you kept
//! it, with Open to read it in its thread and Another for a different one.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div, px};

use crate::state::highlights::Highlight;
use crate::state::{AppState, Route, revisit};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;

pub(super) fn card(all: &[Highlight], p: &Palette, cx: &App) -> Option<AnyElement> {
    let h = &all[revisit::today(all, cx)?];
    let item = h.item;
    let when = crate::util::time::ago_phrase(h.added);
    let open = pill("highlights-revisit-open", "Open", AppIcon::External, false, p).on_click(move |_, _, cx: &mut App| AppState::go(Route::Item(item), cx));
    let another = pill("highlights-revisit-another", "Another", AppIcon::Refresh, false, p).on_click(|_, _, cx: &mut App| revisit::another(cx));
    let head = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(glyph(AppIcon::Sparkles, 14., p.amber))
        .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child("Revisit"))
        .child(div().flex_1().text_xs().text_color(p.subtle).child(format!("A passage you kept {when}")))
        .child(open)
        .child(another);
    let from = if h.article {
        format!("— {}, in {}", h.by, h.title)
    } else {
        format!("— {}, on {}", h.by, h.title)
    };
    let card = div()
        .id("highlights-revisit")
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(16.))
        .rounded(px(16.))
        .border_1()
        .border_color(gradient::with_alpha(p.amber, 0.45))
        .bg(gradient::with_alpha(p.amber, if p.dark { 0.08 } else { 0.06 }))
        .child(head)
        .child(div().pl(px(14.)).border_l_2().border_color(p.amber).text_base().line_height(px(24.)).text_color(p.text).line_clamp(5).child(h.quote.clone()))
        .child(div().text_xs().text_color(p.muted).truncate().child(from))
        .when(!h.note.is_empty(), |el| el.child(div().text_xs().text_color(p.subtle).child(format!("Your note: {}", h.note))));
    Some(card.into_any_element())
}

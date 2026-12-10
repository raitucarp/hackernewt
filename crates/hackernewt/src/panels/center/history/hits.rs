//! History's full-text search: under a story, the comments in its thread
//! (as kept on this computer) that hold every word searched for, with a
//! piece of each around the first word. Clicking one opens it.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, SharedString, div, px};
use hn_cache::thread_search::Hit;

use crate::state::{AppState, Route};
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::marked::marked;
use crate::ui::reach::Reach as _;

/// The lines under a story for its matching comments.
pub fn lines(hits: &[Hit], words: &[String], p: &Palette) -> AnyElement {
    let rows = hits.iter().map(|hit| {
        let id = hit.id;
        div()
            .id(SharedString::from(format!("history-hit-{id}")))
            .flex()
            .items_start()
            .gap(px(8.))
            .ml(px(56.))
            .mr(px(12.))
            .px(px(10.))
            .py(px(5.))
            .rounded(px(8.))
            .cursor_pointer()
            .reach(format!("Comment by {}: {}", hit.by, hit.excerpt), p)
            .hover(|el| el.bg(p.surface_hover))
            .on_click(move |_, _, cx| AppState::go(Route::Item(id), cx))
            .child(div().pt(px(2.)).child(glyph(AppIcon::Comment, 12., p.subtle)))
            .child(div().flex_none().text_xs().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.muted).child(hit.by.clone()))
            .child(div().flex_1().min_w_0().text_xs().text_color(p.muted).child(marked(&hit.excerpt, words, p)))
    });
    div().flex().flex_col().pb(px(4.)).children(rows).into_any_element()
}

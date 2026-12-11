//! A saved post's stand-in card on the Saved page, until its item loads
//! (or when it no longer exists): the title and author kept when saved.

use gpui_kit::prelude::*;
use gpui_kit::{SharedString, div, px};

use crate::state::collections::Bookmark;
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::masonry::{Key, Tile};
use crate::ui::reach::Reach as _;

/// A bookmark whose item has not loaded (or no longer exists).
pub(super) fn stand_in(mark: &Bookmark, p: &Palette) -> Tile {
    let id = mark.id;
    let title = if mark.title.is_empty() { format!("Item {id}") } else { mark.title.clone() };
    let card = div()
        .id(SharedString::from(format!("saved-stub-{id}")))
        .flex()
        .flex_col()
        .gap(px(4.))
        .p(px(14.))
        .rounded(px(16.))
        .border_1()
        .border_color(p.border)
        .bg(gradient::panel(p, 160.))
        .cursor_pointer()
        .reach("Open thread", p)
        .hover(|el| el.bg(p.surface_hover))
        .on_click(move |_, _, cx| AppState::go(Route::Item(id), cx))
        .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(title))
        .child(
            div()
                .flex()
                .gap(px(4.))
                .text_xs()
                .text_color(p.muted)
                .when(!mark.by.is_empty(), |el| el.child("by").child(crate::ui::user_name::UserName::new(format!("pending-{id}"), mark.by.clone()).color(p.muted)).child("·"))
                .child(format!("#{id}")),
        );
    Tile::new(Key::Pending(id), 4, card)
}

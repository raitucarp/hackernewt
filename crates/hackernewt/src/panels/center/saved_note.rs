//! Your note on a saved post, shown above its card on the Saved page.
//! Clicking it edits it; the item's right-click menu adds, edits or
//! removes one (see `ui::save_menu`).

use gpui_kit::prelude::*;
use gpui_kit::{SharedString, div, px};
use hn_api::ItemId;

use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::masonry::Tile;
use crate::ui::reach::Reach as _;

/// `tile` with `note` above it, when there is one.
pub(super) fn noted(tile: Tile, id: ItemId, note: Option<&str>, p: &Palette) -> Tile {
    let Some(note) = note else { return tile };
    let strip = div()
        .id(SharedString::from(format!("saved-note-{id}")))
        .flex()
        .items_start()
        .gap(px(8.))
        .px(px(12.))
        .py(px(8.))
        .rounded(px(12.))
        .bg(p.surface_sunken)
        .border_1()
        .border_color(p.hairline)
        .cursor_pointer()
        .reach("Edit your note", p)
        .hover(|el| el.bg(p.surface_hover))
        .on_click(move |_, window, cx| crate::ui::save_menu::edit_note(id, window, cx))
        .child(div().pt(px(2.)).child(glyph(AppIcon::Quill, 13., p.ember)))
        .child(div().flex_1().min_w_0().text_sm().italic().text_color(p.text).child(note.to_string()));
    let element = div().flex().flex_col().gap(px(6.)).child(strip).child(tile.element).into_any_element();
    Tile { element, estimate: tile.estimate + 1, ..tile }
}

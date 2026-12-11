//! A saved story's read-by date (see `state::read_by`), shown above its
//! card on the Saved page: orange once it's due, quiet before.

use gpui_kit::prelude::*;
use gpui_kit::{SharedString, div, px};
use hn_api::ItemId;

use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::masonry::Tile;

/// `tile` with its date above it, when it has one.
pub(super) fn due(tile: Tile, id: ItemId, by: Option<i64>, p: &Palette) -> Tile {
    let Some(by) = by else { return tile };
    let (said, due) = crate::state::read_by::label(by, &jiff::ZonedDateTime::now());
    let color = if due { p.ember } else { p.muted };
    let chip = div()
        .id(SharedString::from(format!("saved-due-{id}")))
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(10.))
        .py(px(3.))
        .rounded_full()
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(color)
        .when(due, |el| el.bg(gradient::with_alpha(p.ember, 0.12)))
        .child(glyph(AppIcon::Bell, 12., color))
        .child(said);
    let element = div().flex().flex_col().gap(px(4.)).child(div().flex().child(chip)).child(tile.element).into_any_element();
    Tile { element, estimate: tile.estimate + 1, ..tile }
}

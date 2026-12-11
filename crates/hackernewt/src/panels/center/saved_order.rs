//! A collection's own order on the Saved page: with one collection shown
//! and nothing filtered, each card has a strip with its place in line and
//! buttons that move it. Read later is a queue, so this is the order
//! listening to it follows.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, SharedString, div, px};
use hn_api::ItemId;

use crate::state::collections::{self, Place};
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::masonry::Tile;
use crate::ui::reach::Reach as _;

/// `tile` with its place in `collection` above it: `rank` counts from 0.
pub(super) fn ranked(tile: Tile, id: ItemId, rank: usize, total: usize, collection: &SharedString, p: &Palette) -> Tile {
    let button = |name: &str, icon: AppIcon, tip: &str, to: Place, live: bool| -> AnyElement {
        let collection = collection.clone();
        div()
            .id(SharedString::from(format!("saved-order-{name}-{id}")))
            .p(px(4.))
            .rounded(px(6.))
            .when(!live, |el| el.opacity(0.35))
            .when(live, |el| {
                el.cursor_pointer().hover(|el| el.bg(p.surface_hover)).on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    collections::update(cx, |lib| lib.place(&collection, id, to));
                })
            })
            .reach(tip.to_string(), p)
            .child(glyph(icon, 13., p.muted))
            .into_any_element()
    };
    let (first, last) = (rank == 0, rank + 1 == total);
    let strip = div()
        .flex()
        .items_center()
        .gap(px(2.))
        .px(px(10.))
        .py(px(2.))
        .text_xs()
        .text_color(p.subtle)
        .child(div().flex_1().child(format!("{} of {total}", rank + 1)))
        .child(button("top", AppIcon::Upload, "Move to the top", Place::Top, !first))
        .child(button("up", AppIcon::ArrowUp, "Move up", Place::Up, !first))
        .child(button("down", AppIcon::ArrowDown, "Move down", Place::Down, !last))
        .child(button("bottom", AppIcon::Download, "Move to the bottom", Place::Bottom, !last));
    let element = div().flex().flex_col().gap(px(2.)).child(strip).child(tile.element).into_any_element();
    Tile { element, estimate: tile.estimate + 1, ..tile }
}

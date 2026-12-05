//! One story in the feed with its top reply chains laid out as masonry.
//! The link preview joins the masonry as its first tile, so it sits among
//! the comments instead of above them.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, div, px};
use hn_api::Item;

use super::reply_chain;
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::link_preview::LinkPreview;
use crate::ui::masonry::{fit, masonry};
use crate::ui::post::PostCard;

/// Left inset so comments line up with the story text, past the avatar.
const INDENT: f32 = 70.;
/// Rough height of a preview tile, in the units of `reply_chain::weight`.
const PREVIEW_WEIGHT: usize = 11;

pub struct Layout {
    pub columns: usize,
    /// The feed's width; columns that would get too narrow are dropped.
    pub width: f32,
    pub previews: bool,
}

pub fn story_block(story: Item, chains: Vec<Vec<Item>>, selected: bool, layout: Layout, p: &Palette) -> AnyElement {
    let total = story.descendants;
    let has_comments = !chains.is_empty();
    // With no comments the preview stays inside the card, full width.
    let preview = (has_comments && layout.previews).then(|| story.url.clone()).flatten().map(|url| {
        let tile = LinkPreview::new(format!("feed-{}-tile", story.id), &url, story.domain()).visiting(story.clone()).tile();
        (PREVIEW_WEIGHT, tile.into_any_element())
    });
    let tiles: Vec<(usize, AnyElement)> = preview.into_iter().chain(chains.into_iter().map(|chain| (reply_chain::weight(&chain), reply_chain::card(chain, p)))).collect();
    let card = PostCard::new("feed", story).no_divider().selected(selected);
    let card = if has_comments { card.no_preview() } else { card };
    div()
        .flex()
        .flex_col()
        .border_b_1()
        .border_color(p.hairline)
        .child(card)
        .when(has_comments, |el| {
            el.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .pl(px(INDENT))
                    .pr(px(16.))
                    .pb(px(16.))
                    .mt(px(-6.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .text_xs()
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(p.muted)
                            .child(glyph(AppIcon::Thread, 13., p.ember))
                            .child(format!("Top comments · {total} in thread")),
                    )
                    .child(masonry(fit(layout.columns, layout.width - INDENT - 16., 10.), 10., tiles)),
            )
        })
        .into_any_element()
}

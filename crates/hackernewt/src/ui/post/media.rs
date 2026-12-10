//! Pictures under a comment: the images it links to, and thumbnails of the
//! videos, each opening its link in the browser. A picture that can't be
//! downloaded leaves its link as it was (a video still shows its card).

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, ObjectFit, SharedString, div, img, px};
use hn_api::Item;

use crate::state::comment_media::{self, Picture};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::util::browser;
use crate::util::media_links::{self, Media};

const W: f32 = 260.;
const H: f32 = 160.;

fn play(p: &Palette) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .child(div().size(px(44.)).rounded_full().flex().items_center().justify_center().bg(gradient::with_alpha(p.ember, 0.92)).child(glyph(AppIcon::Play, 20., p.on_accent)))
        .into_any_element()
}

fn tile(key: &str, n: usize, media: Media, p: &Palette, cx: &mut App) -> Option<AnyElement> {
    let picture = comment_media::get(media.picture(), cx);
    let video = matches!(media, Media::Video { .. });
    let body = match picture {
        Picture::Ready(path) => img(path).w_full().h(px(H)).object_fit(ObjectFit::Cover).with_fallback(|| div().into_any_element()).into_any_element(),
        Picture::Loading => div().w_full().h(px(H)).bg(p.surface_sunken).into_any_element(),
        Picture::Failed if video => div().w_full().h(px(H)).bg(gradient::panel(p, 135.)).into_any_element(),
        Picture::Failed => return None,
    };
    let url = media.url().to_string();
    let host = url.split("://").nth(1).and_then(|r| r.split('/').next()).unwrap_or_default().trim_start_matches("www.").to_string();
    let label = div()
        .absolute()
        .left(px(8.))
        .bottom(px(8.))
        .px(px(7.))
        .py(px(2.))
        .rounded(px(6.))
        .bg(gradient::with_alpha(p.surface_sunken, 0.85))
        .text_xs()
        .text_color(p.muted)
        .child(if video { "YouTube".to_string() } else { host });
    let tile = div()
        .id(SharedString::from(format!("{key}-media-{n}")))
        .relative()
        .w(px(W))
        .max_w_full()
        .rounded(px(10.))
        .overflow_hidden()
        .border_1()
        .border_color(p.border)
        .cursor_pointer()
        .hover(|el| el.border_color(p.ember))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            browser::open(&url, cx);
        })
        .child(body)
        .when(video, |el| el.child(play(p)))
        .child(label);
    Some(tile.into_any_element())
}

/// The pictures `item`'s text links to, or nothing.
pub fn strip(item: &Item, key: &str, p: &Palette, cx: &mut App) -> Option<AnyElement> {
    let found = media_links::find(item.text.as_deref()?);
    let tiles: Vec<AnyElement> = found.into_iter().enumerate().filter_map(|(n, m)| tile(key, n, m, p, cx)).collect();
    (!tiles.is_empty()).then(|| div().flex().flex_wrap().gap(px(8.)).pt(px(4.)).children(tiles).into_any_element())
}

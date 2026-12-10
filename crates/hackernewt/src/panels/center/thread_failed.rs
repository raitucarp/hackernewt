//! A thread whose post Hacker News didn't send: it may have been removed,
//! or the id is wrong. Instead of loading forever, say so, with Retry and
//! a link to the post on the website.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, div, px};
use hn_api::{ItemId, endpoints};

use crate::state::AppState;
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;

pub(super) fn note(id: ItemId, p: &Palette) -> AnyElement {
    let web = endpoints::item_web(id);
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .p(px(24.))
        .child(glyph(AppIcon::Info, 26., p.muted))
        .child(div().text_base().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(format!("Post #{id} couldn't be loaded")))
        .child(div().text_sm().text_color(p.muted).child("Hacker News sent nothing back. It may have been removed, or the link is wrong."))
        .child(
            div()
                .flex()
                .gap(px(8.))
                .child(pill("thread-retry", "Try again", AppIcon::Refresh, true, p).on_click(move |_, _, cx| AppState::items(cx).update(cx, |store, cx| store.retry(id, cx))))
                .child(pill("thread-on-hn", "Open on Hacker News", AppIcon::External, false, p).on_click(move |_, _, cx| crate::util::browser::open(&web, cx))),
        )
        .into_any_element()
}

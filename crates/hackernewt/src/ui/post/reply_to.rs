//! "Replying to" over a comment shown out of its thread (Live activity,
//! the inbox): resting on the words shows the comment it answers, as the
//! link hover card shows any Hacker News item; clicking opens it.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, SharedString, div};
use hn_api::ItemId;

use crate::state::{AppState, Route};
use crate::theme::Palette;
use crate::ui::link_hover::LinkHover;

pub(super) fn words(key: &str, parent: Option<ItemId>, p: &Palette) -> AnyElement {
    let Some(parent) = parent else { return div().child("Replying to").into_any_element() };
    let url = SharedString::from(format!("https://news.ycombinator.com/item?id={parent}"));
    let text = p.text;
    div()
        .id(SharedString::from(format!("{key}-parent")))
        .cursor_pointer()
        .hover(move |el| el.text_color(text).underline())
        .tooltip(move |_, cx| LinkHover::view(&url, cx))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            AppState::go(Route::Item(parent), cx);
        })
        .child("Replying to")
        .into_any_element()
}

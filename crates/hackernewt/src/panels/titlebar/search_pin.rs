//! **Save search** in the results' header: pin what's typed so it stays in
//! the left panel and counts new matches (see `state::saved_searches`).

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context};

use super::search::SearchBox;
use crate::state::saved_searches;
use crate::theme::Palette;

pub(super) fn toggle(search: &SearchBox, p: &Palette, cx: &mut Context<SearchBox>) -> AnyElement {
    let text = search.query(cx);
    let on = saved_searches::is_pinned(&text, cx);
    let tip = if on {
        "Saved in the left panel. Click to remove it"
    } else {
        "Keep this search in the left panel and count its new posts"
    };
    super::search_header::tab("search-pin", if on { "Saved" } else { "Save search" }, on, p)
        .tooltip(move |window, cx| Tooltip::new(tip).build(window, cx))
        .on_click(cx.listener(move |_, _, window, cx| {
            use gpui_kit::component::WindowExt as _;
            let now = saved_searches::toggle(&text, cx);
            window.push_notification(
                if now {
                    format!("Saved “{text}” in the left panel")
                } else {
                    format!("Removed “{text}” from saved searches")
                },
                cx,
            );
        }))
        .into_any_element()
}

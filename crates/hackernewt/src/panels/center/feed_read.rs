//! Hide read stories: a switch in a feed's header takes the stories you've
//! opened off the page, the same way muted ones are. The selected story
//! stays, so opening its link with `o` doesn't pull it from under you.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, SharedString, div, px};
use hn_api::Item;

use super::feed::FeedView;
use crate::state::{AppState, prefs, reading};
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};

/// Whether `item` is read and hidden on this page.
pub(super) fn hides(view: &FeedView, item: &Item, cx: &App) -> bool {
    prefs::get(cx).hide_read && view.selected != Some(item.id) && reading::mark(item.id, cx).is_some()
}

/// The header switch: "Hide read", or how many read stories it hides here.
pub(super) fn switch(feed: &Entity<FeedView>, p: &Palette, cx: &App) -> AnyElement {
    let on = prefs::get(cx).hide_read;
    let view = feed.read(cx);
    let store = AppState::items(cx).read(cx);
    let hidden = view.page_ids().iter().filter(|id| store.get(**id).is_some_and(|item| hides(view, item, cx))).count();
    let label = match (on, hidden) {
        (false, _) => "Hide read".to_string(),
        (true, 0) => "Read hidden".to_string(),
        (true, n) => format!("{n} read hidden"),
    };
    div()
        .id("feed-hide-read")
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .px(px(10.))
        .h(px(26.))
        .rounded_full()
        .border_1()
        .border_color(if on { p.ember } else { p.border })
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(if on { p.text } else { p.muted })
        .cursor_pointer()
        .hover(|el| el.bg(p.surface_hover))
        .on_click(|_, _, cx| prefs::update(cx, |prefs| prefs.hide_read = !prefs.hide_read))
        .child(glyph(if on { AppIcon::Eye } else { AppIcon::EyeOn }, 13., if on { p.ember } else { p.muted }))
        .child(SharedString::from(label))
        .into_any_element()
}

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
use crate::ui::reach::Reach as _;

/// Whether `item` is read and hidden on this page, under its minimum points,
/// too old, or shown first in another feed.
pub(super) fn hides(view: &FeedView, item: &Item, cx: &App) -> bool {
    let elsewhere = super::feed_seen::elsewhere(view, item, cx);
    read_hidden(view, item, cx) || super::feed_points::below(view, item, cx) || super::feed_age::older(view, item, cx) || elsewhere
}

/// Whether `item` is read and Hide read takes it off this page.
fn read_hidden(view: &FeedView, item: &Item, cx: &App) -> bool {
    prefs::get(cx).hide_read && view.selected != Some(item.id) && reading::mark(item.id, cx).is_some()
}

/// The header switch: "Hide read", or how many read stories it hides here.
pub(super) fn switch(feed: &Entity<FeedView>, p: &Palette, cx: &App) -> AnyElement {
    let on = prefs::get(cx).hide_read;
    let view = feed.read(cx);
    let store = AppState::items(cx).read(cx);
    let hidden = view.page_ids().iter().filter(|id| store.get(**id).is_some_and(|item| read_hidden(view, item, cx))).count();
    let label = match (on, hidden) {
        (false, _) => "Hide read".to_string(),
        (true, 0) => "Read hidden".to_string(),
        (true, n) => format!("{n} read hidden"),
    };
    let run = |cx: &mut App| prefs::update(cx, |prefs| prefs.hide_read = !prefs.hide_read);
    toggle("feed-hide-read", SharedString::from(label), if on { AppIcon::Eye } else { AppIcon::EyeOn }, on, p, run)
}

/// A switch in the feed's header, orange while on.
pub(super) fn toggle(id: &'static str, label: SharedString, icon: AppIcon, on: bool, p: &Palette, run: impl Fn(&mut App) + 'static) -> AnyElement {
    div()
        .id(id)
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
        .reach(label.clone(), p)
        .hover(|el| el.bg(p.surface_hover))
        .on_click(move |_, _, cx| run(cx))
        .child(glyph(icon, 13., if on { p.ember } else { p.muted }))
        .child(label)
        .into_any_element()
}

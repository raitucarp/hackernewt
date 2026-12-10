//! Your own feeds in the left panel, under the feeds: each one's name and
//! what it narrows. Clicking one opens it; × takes it away (with Undo).

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px};

use crate::state::custom_feeds::{self, Feed};
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

/// The heading and one row per feed; nothing when there are none.
pub fn section(root: &Route, p: &Palette, cx: &App) -> Vec<AnyElement> {
    let list = custom_feeds::list(cx);
    if list.is_empty() {
        return Vec::new();
    }
    let mut out = vec![div().px(px(12.)).pt(px(10.)).pb(px(4.)).text_xs().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.subtle).child("YOUR FEEDS").into_any_element()];
    out.extend(list.iter().map(|feed| row(feed, *root == Route::Custom(feed.id.clone()), p)));
    out
}

fn row(feed: &Feed, active: bool, p: &Palette) -> AnyElement {
    let group: SharedString = format!("my-feed-{}", feed.id).into();
    let (open, gone) = (feed.id.clone(), feed.id.clone());
    div()
        .id(group.clone())
        .group(group.clone())
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(12.))
        .py(px(7.))
        .rounded(px(12.))
        .cursor_pointer()
        .reach(feed.name.clone(), p)
        .when(active, |el| el.bg(gradient::accent_soft(p, 90., 0.14)))
        .when(!active, |el| el.hover(|el| el.bg(p.surface_hover)))
        .on_click(move |_, _, cx| AppState::go(Route::Custom(open.clone()), cx))
        .child(glyph(AppIcon::Funnel, 14., if active { p.ember } else { p.muted }))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(div().truncate().text_sm().text_color(if active { p.text } else { p.muted }).child(feed.name.clone()))
                .child(div().truncate().text_xs().text_color(p.subtle).child(feed.summary())),
        )
        .child(
            div()
                .id(SharedString::from(format!("my-feed-remove-{}", feed.id)))
                .invisible()
                .group_hover(group, |el| el.visible())
                .px(px(4.))
                .rounded(px(6.))
                .text_color(p.subtle)
                .hover(|el| el.text_color(p.text).bg(p.surface_sunken))
                .tooltip(|window, cx| Tooltip::new("Remove this feed").build(window, cx))
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    remove(&gone, window, cx);
                })
                .child("×"),
        )
        .into_any_element()
}

/// Take feed `id` away, offering Undo; leave its page if it was open.
pub fn remove(id: &str, window: &mut gpui_kit::Window, cx: &mut App) {
    let Some(taken) = custom_feeds::remove(id, cx) else { return };
    if AppState::nav(cx).read(cx).current() == &Route::Custom(id.to_string()) {
        AppState::go(Route::Feed(taken.1.base), cx);
    }
    let name = taken.1.name.clone();
    let taken = std::cell::RefCell::new(Some(taken));
    crate::ui::undo::offer(
        format!("Removed {name}"),
        move |_, cx| {
            if let Some(back) = taken.borrow_mut().take() {
                custom_feeds::restore(back, cx);
            }
        },
        window,
        cx,
    );
}

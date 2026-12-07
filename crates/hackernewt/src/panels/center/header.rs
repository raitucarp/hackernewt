//! The center column's header: back arrow, title, and for feeds the
//! "new stories" pill and live status.

use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Entity, SharedString, div, px};

use super::feed::FeedView;
use super::feed_header;
use crate::state::AppState;
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};

pub(super) fn bar(title: SharedString, feed: Option<&Entity<FeedView>>, p: &Palette, cx: &mut App) -> Div {
    let p = *p;
    let can_back = AppState::nav(cx).read(cx).can_go_back();
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(10.))
        .h(px(52.))
        .px(px(14.))
        .border_b_1()
        .border_color(p.hairline)
        .when(can_back, |el| {
            el.child(
                div()
                    .id("center-back")
                    .size(px(32.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .cursor_pointer()
                    .hover(|el| el.bg(p.surface_hover))
                    .on_click(|_, _, cx| AppState::nav(cx).update(cx, |nav, cx| nav.back(cx)))
                    .child(glyph(AppIcon::Back, 16., p.text)),
            )
        })
        .child(div().text_lg().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child(title))
        .map(|el| match feed {
            Some(feed) => {
                let (pill, status) = feed_header::extras(feed, &p, cx);
                el.child(div().flex_1().flex().justify_center().children(pill)).child(status)
            }
            None => el,
        })
}

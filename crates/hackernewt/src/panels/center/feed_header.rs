//! What a feed adds to the center header, beside its title: the "rankings
//! updated" pill in the middle and the live status on the right.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, SharedString, div, px};

use super::feed::FeedView;
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::live_dot::{live_dot, status_label};
use crate::ui::reach::Reach as _;
use crate::util::format;

impl FeedView {
    /// Take the held ranking and go back to the first story.
    pub(super) fn show_rankings(&mut self, cx: &mut Context<Self>) {
        if let Some(ids) = self.pending.take() {
            self.apply_ids(ids, cx);
        }
        self.scroll_to_story(0);
        cx.notify();
    }
}

fn ranking_pill(feed: Entity<FeedView>, p: &Palette) -> AnyElement {
    div()
        .id("feed-ranking")
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(14.))
        .h(px(30.))
        .rounded_full()
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(p.on_accent)
        .bg(gradient::accent(p, 90.))
        .cursor_pointer()
        .reach("Show the updated rankings", p)
        .hover(|el| el.opacity(0.9))
        .on_click(move |_, _, cx| feed.update(cx, |feed, cx| feed.show_rankings(cx)))
        .child(glyph(AppIcon::Refresh, 13., p.on_accent))
        .child("Rankings updated · show")
        .into_any_element()
}

/// (middle, right) of the header for `feed`.
pub fn extras(feed: &Entity<FeedView>, p: &Palette, cx: &App) -> (Option<AnyElement>, AnyElement) {
    let view = feed.read(cx);
    let pill = view.pending.is_some().then(|| ranking_pill(feed.clone(), p));
    let status = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.))
        .text_xs()
        .text_color(p.subtle)
        .child(super::feed_compact::switch(p, cx))
        .child(super::feed_points::switch(feed, p, cx))
        .child(super::feed_age::switch(feed, p, cx))
        .child(super::stories::save_button(view.kind, super::feed_points::floor(view.kind, cx), p))
        .child(super::feed_read::switch(feed, p, cx))
        .child(live_dot(SharedString::from(format!("feed-live-{}", view.kind.key())), view.status, p))
        .child(format!("{} · {} stories", status_label(view.status), format::compact(view.ids.len() as i64)))
        .into_any_element();
    (pill, status)
}

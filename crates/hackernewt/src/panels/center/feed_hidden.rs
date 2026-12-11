//! When every story on a feed's page is hidden (read with Hide read on,
//! under the minimum points, older than the feed allows, shown first in
//! another feed, or muted by a filter), a note says so instead
//! of a blank page, with a button for each reason that undoes it.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, div, px};

use super::feed::FeedView;
use crate::state::{AppState, prefs, reading, settings_tab};
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;

/// Why the stories on this page are hidden, counted: (read, low, old, seen, muted).
fn reasons(view: &FeedView, cx: &App) -> Option<(usize, usize, usize, usize, usize)> {
    let store = AppState::items(cx).read(cx);
    let page = view.page_ids();
    let stories: Vec<_> = page.iter().map(|id| store.get(*id)).collect::<Option<Vec<_>>>()?;
    if stories.is_empty() || stories.iter().any(|s| crate::state::filters::shows(s, cx) && !super::feed_read::hides(view, s, cx)) {
        return None;
    }
    let hide_read = prefs::get(cx).hide_read;
    let read = stories.iter().filter(|s| hide_read && reading::mark(s.id, cx).is_some()).count();
    let low = stories.iter().filter(|s| super::feed_points::below(view, s, cx)).count();
    let old = stories.iter().filter(|s| super::feed_age::older(view, s, cx)).count();
    let seen = stories.iter().filter(|s| super::feed_seen::elsewhere(view, s, cx)).count();
    let muted = stories.iter().filter(|s| !crate::state::filters::shows(s, cx)).count();
    Some((read, low, old, seen, muted))
}

/// The note, when the whole page is hidden.
pub(super) fn note(view: &FeedView, p: &Palette, cx: &mut Context<FeedView>) -> Option<AnyElement> {
    let (read, low, old, seen, muted) = reasons(view, cx)?;
    let total = view.page_ids().len();
    let list = view.kind;
    let mut why = Vec::new();
    if read > 0 {
        why.push(format!("{read} read"));
    }
    if low > 0 {
        why.push(format!("{low} under {} points", super::feed_points::floor(list, cx)));
    }
    if old > 0 {
        why.push(format!("{old} older than {}", super::feed_age::span(super::feed_age::limit(list, cx))));
    }
    if seen > 0 {
        why.push(format!("{seen} seen in another feed"));
    }
    if muted > 0 {
        why.push(format!("{muted} muted"));
    }
    let more = view.page + 1 < view.pages();
    Some(
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.))
            .mx(px(12.))
            .my(px(16.))
            .p(px(24.))
            .rounded(px(14.))
            .bg(p.surface_sunken)
            .border_1()
            .border_color(p.hairline)
            .child(glyph(AppIcon::Eye, 22., p.muted))
            .child(div().text_base().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(format!("All {total} stories on this page are hidden")))
            .child(div().text_sm().text_color(p.muted).child(why.join(" · ")))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .justify_center()
                    .gap(px(8.))
                    .when(read > 0, |el| {
                        el.child(pill("feed-hidden-read", "Show read stories", AppIcon::EyeOn, false, p).on_click(|_, _, cx| prefs::update(cx, |p| p.hide_read = false)))
                    })
                    .when(low > 0, |el| {
                        el.child(pill("feed-hidden-points", "Show every story", AppIcon::Trend, false, p).on_click(move |_, _, cx| {
                            prefs::update(cx, |p| {
                                p.min_points.remove(&list);
                            })
                        }))
                    })
                    .when(old > 0, |el| {
                        el.child(pill("feed-hidden-age", "Show any age", AppIcon::Clock, false, p).on_click(move |_, _, cx| {
                            prefs::update(cx, |p| {
                                p.max_age.remove(&list);
                            })
                        }))
                    })
                    .when(seen > 0, |el| {
                        el.child(pill("feed-hidden-seen", "Show them here too", AppIcon::Swap, false, p).on_click(|_, _, cx| prefs::update(cx, |p| p.hide_seen = false)))
                    })
                    .when(muted > 0, |el| {
                        el.child(
                            pill("feed-hidden-filters", "Open filters", AppIcon::Shield, false, p).on_click(|_, _, cx| settings_tab::open(settings_tab::SettingsTab::Filters, cx)),
                        )
                    })
                    .when(more, |el| {
                        el.child(pill("feed-hidden-next", "Next page", AppIcon::ChevronRight, true, p).on_click(cx.listener(|this, _, _, cx| this.set_page(this.page + 1, cx))))
                    }),
            )
            .into_any_element(),
    )
}

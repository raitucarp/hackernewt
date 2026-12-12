//! Saved searches in the left panel, under the pages: each pinned search
//! with how many posts matched it since you last opened it. Clicking one
//! runs it in the title bar's box; the bell silences its notifications
//! alone (and stays showing while off); × unpins it.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px};

use crate::state::{saved_searches, search_alerts};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;
use crate::util::format;

/// The heading and one row per saved search; nothing when there are none.
pub fn section(p: &Palette, cx: &App) -> Vec<AnyElement> {
    let list = saved_searches::list(cx);
    if list.is_empty() {
        return Vec::new();
    }
    let mut out = vec![div().px(px(12.)).pt(px(10.)).pb(px(4.)).text_xs().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.subtle).child("SAVED SEARCHES").into_any_element()];
    out.extend(list.into_iter().enumerate().map(|(ix, pinned)| row(ix, pinned.text, p, cx)));
    out
}

fn row(ix: usize, text: String, p: &Palette, cx: &App) -> AnyElement {
    let fresh = saved_searches::fresh(&text, cx);
    let group: SharedString = format!("saved-search-{ix}").into();
    let (run, unpin, bell) = (text.clone(), text.clone(), text.clone());
    let rings = search_alerts::rings(&text, cx);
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
        .reach(text.clone(), p)
        .hover(|el| el.bg(p.surface_hover))
        .on_click(move |_, _, cx| {
            saved_searches::opened(&run, cx);
            crate::panels::titlebar::ask(run.clone(), cx);
        })
        .child(glyph(AppIcon::Search, 14., if fresh > 0 { p.ember } else { p.muted }))
        .child(div().flex_1().min_w_0().truncate().text_sm().text_color(if fresh > 0 { p.text } else { p.muted }).child(text))
        .when(fresh > 0, |el| {
            el.child(
                div()
                    .px(px(6.))
                    .h(px(18.))
                    .flex()
                    .items_center()
                    .rounded_full()
                    .bg(gradient::accent(p, 90.))
                    .text_xs()
                    .text_color(p.on_accent)
                    .child(format::compact(fresh as i64)),
            )
        })
        .child(
            div()
                .id(SharedString::from(format!("saved-search-bell-{ix}")))
                .when(rings, |el| el.invisible().group_hover(group.clone(), |el| el.visible()))
                .p(px(3.))
                .rounded(px(6.))
                .hover(|el| el.bg(p.surface_sunken))
                .tooltip(move |window, cx| Tooltip::new(if rings { "Stop notifying for this search" } else { "Notify me for this search again" }).build(window, cx))
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    search_alerts::toggle_ring(&bell, cx);
                })
                .child(glyph(if rings { AppIcon::Bell } else { AppIcon::BellOff }, 12., p.subtle)),
        )
        .child(
            div()
                .id(SharedString::from(format!("saved-search-unpin-{ix}")))
                .invisible()
                .group_hover(group, |el| el.visible())
                .px(px(4.))
                .rounded(px(6.))
                .text_color(p.subtle)
                .hover(|el| el.text_color(p.text).bg(p.surface_sunken))
                .tooltip(|window, cx| Tooltip::new("Remove this saved search").build(window, cx))
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    saved_searches::toggle(&unpin, cx);
                })
                .child("×"),
        )
        .into_any_element()
}

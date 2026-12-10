//! Pinned threads at the top of the left panel (see `state::pinned`): each
//! story's title, with how many comments came since you last read it.
//! Clicking one opens the thread; × unpins it.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px};

use crate::state::{AppState, Route, pinned, reading};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;
use crate::util::format;

/// The heading and one row per pin; nothing when there are none.
pub fn section(root: &Route, p: &Palette, cx: &App) -> Vec<AnyElement> {
    let pins = pinned::list(cx);
    if pins.is_empty() {
        return Vec::new();
    }
    let mut out = vec![div().px(px(12.)).pt(px(4.)).pb(px(4.)).text_xs().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.subtle).child("PINNED").into_any_element()];
    out.extend(pins.iter().map(|pin| row(pin, root, p, cx)));
    out.push(div().mx(px(12.)).my(px(6.)).h(px(1.)).bg(p.hairline).into_any_element());
    out
}

fn row(pin: &pinned::Pin, root: &Route, p: &Palette, cx: &App) -> AnyElement {
    let id = pin.id;
    let item = AppState::items(cx).read(cx).get(id).cloned();
    let title = item.as_ref().map(|i| i.title().to_string()).filter(|t| !t.is_empty()).unwrap_or_else(|| pin.title.clone());
    let title = if title.is_empty() { format!("Story {id}") } else { title };
    let fresh = item.as_ref().and_then(|i| reading::mark(id, cx).map(|m| m.new_since(u32::try_from(i.descendants.max(0)).unwrap_or(0)))).unwrap_or(0);
    let active = *root == Route::Item(id);
    let group: SharedString = format!("pinned-{id}").into();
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
        .reach(title.clone(), p)
        .when(active, |el| el.bg(p.surface_hover))
        .hover(|el| el.bg(p.surface_hover))
        .on_click(move |_, _, cx| AppState::go(Route::Item(id), cx))
        .child(glyph(AppIcon::Pin, 14., p.ember))
        .child(div().flex_1().min_w_0().truncate().text_sm().text_color(p.text).child(title))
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
                    .child(format!("+{}", format::compact(fresh as i64))),
            )
        })
        .child(
            div()
                .id(SharedString::from(format!("pinned-unpin-{id}")))
                .invisible()
                .group_hover(group, |el| el.visible())
                .px(px(4.))
                .rounded(px(6.))
                .text_color(p.subtle)
                .hover(|el| el.text_color(p.text).bg(p.surface_sunken))
                .tooltip(|window, cx| Tooltip::new("Unpin this thread").build(window, cx))
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    pinned::unpin(id, cx);
                })
                .child("×"),
        )
        .into_any_element()
}

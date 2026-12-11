//! A story title that remembers you: dimmed once read, with a "+N new"
//! badge when comments arrived since the last visit, and a Retitled chip
//! (the old title on hover) when its title changed (see `state::retitled`).

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px, relative, rems};
use hn_api::Item;

use super::Density;
use crate::state::reading;
use crate::theme::Palette;
use crate::ui::chip::{Chip, Tone};

pub fn title(item: &Item, text: String, density: Density, p: &Palette, cx: &App) -> AnyElement {
    let mark = if density == Density::Focus { None } else { reading::mark(item.id, cx) };
    let fresh = mark.map(|m| m.new_since(u32::try_from(item.descendants.max(0)).unwrap_or(0))).unwrap_or(0);
    let size = if density == Density::Compact { 1.03 } else { 1.18 };
    let retitled = crate::state::retitled::before(item.id, cx).map(|old| {
        let tip = SharedString::from(format!("Was: {old}"));
        div()
            .id(SharedString::from(format!("retitled-{}", item.id)))
            .flex_none()
            .mt(px(3.))
            .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            .child(Chip::new("Retitled", Tone::Violet))
    });
    div()
        .flex()
        .items_start()
        .gap(px(8.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(rems(size))
                .line_height(relative(1.38))
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(if mark.is_some() { p.muted } else { p.text })
                .child(text),
        )
        .children(retitled)
        .when(fresh > 0, |el| el.child(div().flex_none().mt(px(3.)).child(Chip::new(format!("+{fresh} new"), Tone::Accent))))
        .into_any_element()
}

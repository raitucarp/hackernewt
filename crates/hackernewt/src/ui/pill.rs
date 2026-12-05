//! Rounded action buttons: a solid accent primary and a quiet secondary.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{Div, SharedString, Stateful, div, px};

use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};

pub fn pill(id: impl Into<SharedString>, label: impl Into<SharedString>, icon: AppIcon, primary: bool, p: &Palette) -> Stateful<Div> {
    let fg = if primary { p.on_accent } else { p.text };
    div()
        .id(id.into())
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .px(px(12.))
        .h(px(30.))
        .rounded_full()
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(fg)
        .cursor_pointer()
        .map(|el| {
            if primary {
                el.bg(gradient::accent(p, 90.))
            } else {
                el.bg(p.surface_hover).border_1().border_color(p.border)
            }
        })
        .hover(|el| el.opacity(0.88))
        .child(glyph(icon, 13., fg))
        .child(label.into())
}

/// A square icon-only variant with a tooltip.
pub fn icon_pill(id: impl Into<SharedString>, icon: AppIcon, tip: &'static str, p: &Palette) -> Stateful<Div> {
    div()
        .id(id.into())
        .size(px(28.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(9.))
        .cursor_pointer()
        .hover(|el| el.bg(p.surface_hover))
        .tooltip(move |window, cx| Tooltip::new(tip).build(window, cx))
        .child(glyph(icon, 14., p.muted))
}

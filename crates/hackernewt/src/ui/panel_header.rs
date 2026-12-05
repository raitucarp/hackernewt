//! Section titles inside panels.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, Window, div, px};

use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};

#[derive(IntoElement)]
pub struct PanelHeader {
    icon: AppIcon,
    title: SharedString,
    trailing: Vec<AnyElement>,
}

impl PanelHeader {
    pub fn new(icon: AppIcon, title: impl Into<SharedString>) -> Self {
        Self { icon, title: title.into(), trailing: Vec::new() }
    }

    pub fn trailing(mut self, el: impl IntoElement) -> Self {
        self.trailing.push(el.into_any_element());
        self
    }
}

impl RenderOnce for PanelHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .px(px(14.))
            .h(px(40.))
            .child(glyph(self.icon, 15., p.ember))
            .child(div().flex_1().text_xs().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.muted).child(self.title.to_uppercase()))
            .children(self.trailing)
    }
}

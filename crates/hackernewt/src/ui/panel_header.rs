//! Section titles inside panels.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, Window, div, px};

use crate::state::{AppState, Route};
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

#[derive(IntoElement)]
pub struct PanelHeader {
    icon: AppIcon,
    title: SharedString,
    trailing: Vec<AnyElement>,
    opens: Option<Route>,
}

impl PanelHeader {
    pub fn new(icon: AppIcon, title: impl Into<SharedString>) -> Self {
        Self { icon, title: title.into(), trailing: Vec::new(), opens: None }
    }

    /// Clicking the header opens `route` (the section as a full page).
    pub fn opens(mut self, route: Route) -> Self {
        self.opens = Some(route);
        self
    }

    pub fn trailing(mut self, el: impl IntoElement) -> Self {
        self.trailing.push(el.into_any_element());
        self
    }
}

impl RenderOnce for PanelHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = *Palette::get(cx);
        let id = format!("panel-header-{}", self.title);
        div()
            .id(gpui_kit::SharedString::from(id))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .px(px(14.))
            .h(px(40.))
            .child(glyph(self.icon, 15., p.ember))
            .child(div().flex_1().text_xs().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.muted).child(self.title.to_uppercase()))
            .children(self.trailing)
            .when_some(self.opens, |el, route| {
                el.cursor_pointer()
                    .reach("Open as a page", &p)
                    .hover(|el| el.bg(p.surface_hover))
                    .tooltip(|window, cx| gpui_kit::component::tooltip::Tooltip::new("Open as a page").build(window, cx))
                    .on_click(move |_, _, cx| AppState::go(route.clone(), cx))
                    .child(glyph(AppIcon::ChevronRight, 14., p.subtle))
            })
    }
}

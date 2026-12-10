//! Pagination as a row of dots; the current page stretches into a gradient pill.

use std::rc::Rc;

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{App, SharedString, Window, div, px};

use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

type OnSelect = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Pager {
    pages: usize,
    current: usize,
    on_select: OnSelect,
}

impl Pager {
    pub fn new(pages: usize, current: usize, on_select: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        Self { pages, current, on_select: Rc::new(on_select) }
    }
}

fn arrow(id: &'static str, flip: bool, target: Option<usize>, on: OnSelect, p: &Palette) -> impl IntoElement {
    let enabled = target.is_some();
    div()
        .id(id)
        .size(px(28.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .when(flip, |el| el.child(div().child(glyph(AppIcon::Back, 14., p.muted).with_transformation(gpui_kit::Transformation::rotate(gpui_kit::radians(std::f32::consts::PI))))))
        .when(!flip, |el| el.child(glyph(AppIcon::Back, 14., p.muted)))
        .when(!enabled, |el| el.opacity(0.35))
        .when(enabled, |el| el.tooltip(move |window, cx| Tooltip::new(if flip { "Next page (N)" } else { "Previous page (P)" }).build(window, cx)))
        .when_some(target, |el, page| {
            el.cursor_pointer().reach(if flip { "Next page" } else { "Previous page" }, p).hover(|el| el.bg(p.surface_hover)).on_click(move |_, window, cx| on(&page, window, cx))
        })
}

impl RenderOnce for Pager {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = *Palette::get(cx);
        let prev = self.current.checked_sub(1);
        let next = (self.current + 1 < self.pages).then_some(self.current + 1);
        div()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .py(px(18.))
            .child(arrow("pager-prev", false, prev, self.on_select.clone(), &p))
            .child(div().flex().items_center().gap(px(7.)).children((0..self.pages).map(|ix| {
                let active = ix == self.current;
                let on = self.on_select.clone();
                div()
                    .id(SharedString::from(format!("pager-{ix}")))
                    .h(px(9.))
                    .w(px(if active { 26. } else { 9. }))
                    .rounded_full()
                    .cursor_pointer()
                    .reach(format!("Page {}", ix + 1), &p)
                    .map(|el| if active { el.bg(gradient::accent(&p, 90.)) } else { el.bg(p.border) })
                    .hover(|el| el.bg(gradient::with_alpha(p.ember, 0.6)))
                    .tooltip(move |window, cx| Tooltip::new(format!("Page {}", ix + 1)).build(window, cx))
                    .on_click(move |_, window, cx| on(&ix, window, cx))
            })))
            .child(arrow("pager-next", true, next, self.on_select.clone(), &p))
            .child(div().text_xs().text_color(p.subtle).child(format!("Page {} of {}", self.current + 1, self.pages.max(1))))
    }
}

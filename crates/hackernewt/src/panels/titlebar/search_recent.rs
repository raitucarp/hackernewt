//! Recent searches: in an empty search box, the list under it shows the
//! searches you ran last. Click one (or pick it with the arrows and press
//! Enter) to search it again; × forgets one, Clear forgets them all.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, Window, div, px};

use super::search::SearchBox;
use crate::state::recent_searches;
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::key_hints;

impl SearchBox {
    /// The box is empty and there are searches to offer.
    pub(super) fn showing_recent(&self, cx: &Context<Self>) -> bool {
        !self.recent.is_empty() && self.query(cx).is_empty()
    }

    /// Keep the text in the box as the newest recent search.
    pub(super) fn remember(&mut self, cx: &mut Context<Self>) {
        let text = self.query(cx);
        if !text.is_empty() {
            recent_searches::add(&mut self.recent, &text);
            recent_searches::save(&self.recent, cx);
        }
    }

    /// Search recent search `ix` again.
    pub(super) fn recall(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = self.recent.get(ix).cloned() {
            self.show(&text, window, cx);
            self.remember(cx);
        }
    }

    /// Forget recent search `ix`, or all of them.
    fn forget(&mut self, ix: Option<usize>, cx: &mut Context<Self>) {
        match ix {
            Some(ix) if ix < self.recent.len() => drop(self.recent.remove(ix)),
            _ => self.recent.clear(),
        }
        recent_searches::save(&self.recent, cx);
        self.selected = None;
        self.open = !self.recent.is_empty();
        cx.notify();
    }
}

fn row(ix: usize, text: &str, selected: bool, p: &Palette, cx: &mut Context<SearchBox>) -> AnyElement {
    let forget = div()
        .id(SharedString::from(format!("search-recent-forget-{ix}")))
        .rounded_full()
        .p(px(4.))
        .cursor_pointer()
        .hover(|el| el.bg(p.surface_hover))
        .on_click(cx.listener(move |this, _, _, cx| {
            cx.stop_propagation();
            this.forget(Some(ix), cx);
        }))
        .child(glyph(AppIcon::WinClose, 10., p.subtle));
    div()
        .id(SharedString::from(format!("search-recent-{ix}")))
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(14.))
        .py(px(7.))
        .cursor_pointer()
        .map(|el| {
            if selected {
                el.bg(gradient::with_alpha(p.ember, 0.12))
            } else {
                el.hover(|el| el.bg(p.surface_hover))
            }
        })
        .on_click(cx.listener(move |this, _, window, cx| this.recall(ix, window, cx)))
        .child(glyph(AppIcon::Clock, 14., p.muted))
        .child(div().flex_1().min_w_0().truncate().text_sm().text_color(p.text).child(text.to_string()))
        .child(forget)
        .into_any_element()
}

pub(super) fn render(search: &SearchBox, cx: &mut Context<SearchBox>) -> AnyElement {
    let p = *Palette::get(cx);
    let clear = div()
        .id("search-recent-clear")
        .px(px(10.))
        .py(px(3.))
        .rounded_full()
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(p.muted)
        .cursor_pointer()
        .hover(|el| el.bg(p.surface_hover).text_color(p.text))
        .on_click(cx.listener(|this, _, _, cx| this.forget(None, cx)))
        .child("Clear");
    let header = div()
        .flex()
        .items_center()
        .px(px(14.))
        .py(px(8.))
        .border_b_1()
        .border_color(p.hairline)
        .child(div().flex_1().text_xs().text_color(p.muted).child("Recent searches"))
        .child(clear);
    let rows: Vec<AnyElement> = search.recent.iter().enumerate().map(|(ix, text)| row(ix, text, search.selected == Some(ix), &p, cx)).collect();
    div().flex().flex_col().child(header).child(div().py(px(4.)).children(rows)).child(key_hints::bar(&p)).into_any_element()
}

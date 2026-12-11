//! The back-and-forth between two people, from a reply's right-click menu:
//! the comments they wrote to each other, as a conversation, one side
//! each, with the replies that kept it going loading as you read.

use std::time::Duration;

use gpui_kit::component::WindowExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{App, SharedString, Window, div, px};
use hn_api::{Item, ItemId};

use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::reach::Reach as _;
use crate::util::exchange::{self, Exchange};
use crate::util::{html, time};

fn read(id: ItemId, cx: &App) -> Option<Exchange> {
    let store = AppState::items(cx).read(cx);
    exchange::of(id, |i| store.get(i))
}

/// Who started it, for the menu: "The back-and-forth with @bo".
pub fn other(item: &Item, cx: &App) -> Option<String> {
    let x = read(item.id, cx)?;
    Some(if x.between.0 == item.author() { x.between.1 } else { x.between.0 })
}

fn bubble(item: &Item, left: bool, p: &Palette) -> impl IntoElement {
    let id = item.id;
    let color = if left { p.lagoon } else { p.ember };
    div().flex().when(!left, |el| el.justify_end()).child(
        div()
            .id(SharedString::from(format!("exchange-{id}")))
            .max_w(px(470.))
            .flex()
            .flex_col()
            .gap(px(4.))
            .px(px(12.))
            .py(px(8.))
            .rounded(px(14.))
            .bg(gradient::with_alpha(color, 0.10))
            .border_1()
            .border_color(gradient::with_alpha(color, 0.35))
            .cursor_pointer()
            .reach("Open this comment", p)
            .on_click(move |_, window, cx| {
                window.close_dialog(cx);
                AppState::go(Route::Item(id), cx);
            })
            .child(div().text_xs().text_color(color).child(format!("{} · {}", item.author(), time::ago_phrase(item.time))))
            .child(div().text_sm().text_color(p.text).child(html::plain(item.text.as_deref().unwrap_or_default()))),
    )
}

fn load(id: ItemId, cx: &mut App) {
    cx.spawn(async move |cx| {
        for _ in 0..20 {
            let missing = cx.update(|cx| read(id, cx).map(|x| x.missing).unwrap_or_default());
            if missing.is_empty() {
                return;
            }
            cx.update(|cx| AppState::items(cx).update(cx, |store, cx| store.ensure(missing, cx)));
            cx.background_executor().timer(Duration::from_millis(500)).await;
        }
    })
    .detach();
}

/// Open the conversation comment `id` is part of.
pub fn open(id: ItemId, window: &mut Window, cx: &mut App) {
    if read(id, cx).is_none() {
        return;
    }
    load(id, cx);
    window.open_dialog(cx, move |dialog, _, cx| {
        let p = *Palette::get(cx);
        let Some(x) = read(id, cx) else { return dialog };
        let n = x.comments.len();
        let more = if x.missing.is_empty() { String::new() } else { " · loading the replies…".into() };
        let line = format!("{n} comments between them, oldest first. Click one to open it in the thread{more}");
        dialog.title(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).child(format!("{} and {}", x.between.0, x.between.1))).w(px(640.)).child(
            div()
                .id("exchange")
                .max_h(px(560.))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(div().text_sm().text_color(p.muted).child(line))
                .children(x.comments.iter().map(|c| bubble(c, c.author() == x.between.0, &p))),
        )
    });
}

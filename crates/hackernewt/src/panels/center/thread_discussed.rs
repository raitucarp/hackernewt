//! The "Discussed N times before" card under a story: earlier threads
//! about the same link (see `state::discussed`), most points first. Three
//! show at first; the rest open with "Show all". "Compare" sets them side
//! by side (see `ui::story_compare`).

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, div, px};

use super::thread::ThreadView;
use crate::state::discussed::{self, Earlier};
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;
use crate::util::{format, time};

const FIRST: usize = 3;

impl ThreadView {
    pub(super) fn discussed_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(earlier) = self.item(self.id, cx).and_then(|item| discussed::of(&item, cx)) else { return div().into_any_element() };
        let p = *Palette::get(cx);
        let all = self.all_discussed || earlier.len() <= FIRST + 1;
        let times = match earlier.len() {
            1 => "once".to_string(),
            2 => "twice".to_string(),
            n => format!("{n} times"),
        };
        let rows = earlier.iter().take(if all { usize::MAX } else { FIRST }).map(|e| line(e, &p));
        let (story, beside) = (self.item(self.id, cx), earlier.clone());
        let compare = crate::ui::pill::pill("discussed-compare", "Compare", AppIcon::Swap, false, &p).on_click(move |_, window, cx| {
            if let Some(story) = &story {
                crate::ui::story_compare::open(story, beside.clone(), window, cx);
            }
        });
        let more = (!all).then(|| {
            div()
                .id("discussed-all")
                .text_xs()
                .text_color(p.ember)
                .cursor_pointer()
                .reach("Show every earlier discussion", &p)
                .hover(|el| el.underline())
                .on_click(cx.listener(|this, _, _, cx| {
                    this.all_discussed = true;
                    this.sync(None, cx);
                }))
                .child(format!("Show all {}", earlier.len()))
        });
        div()
            .mx(px(12.))
            .mb(px(8.))
            .p(px(14.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .rounded(px(16.))
            .border_1()
            .border_color(p.border)
            .bg(gradient::panel(&p, 160.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(glyph(AppIcon::Comment, 15., p.ember))
                    .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(format!("Discussed {times} before")))
                    .child(div().flex_1())
                    .child(div().text_xs().text_color(p.subtle).child("Same link, earlier threads"))
                    .child(compare),
            )
            .children(rows)
            .children(more)
            .into_any_element()
    }
}

/// One earlier thread: its title, then points, comments and the day.
pub(super) fn line(e: &Earlier, p: &Palette) -> AnyElement {
    let id = e.id;
    let meta = format!(
        "{} {} · {} {} · {}",
        format::compact(e.points),
        if e.points == 1 { "point" } else { "points" },
        format::compact(e.comments),
        if e.comments == 1 { "comment" } else { "comments" },
        time::day_heading(e.time, hn_cache::now())
    );
    div()
        .id(SharedString::from(format!("discussed-{id}")))
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(10.))
        .py(px(7.))
        .rounded(px(10.))
        .cursor_pointer()
        .reach(e.title.clone(), p)
        .hover(|el| el.bg(p.surface_hover))
        .on_click(move |_, _, cx| AppState::go(Route::Item(id), cx))
        .child(div().flex_1().min_w_0().truncate().text_sm().text_color(p.text).child(e.title.clone()))
        .child(div().flex_none().text_xs().text_color(p.muted).child(meta))
        .into_any_element()
}

impl ThreadView {
    /// "Related discussions": other stories whose titles share this one's
    /// telling words (see `state::related`), most points first.
    pub(super) fn related_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(related) = self.item(self.id, cx).filter(|i| !i.is_comment()).and_then(|item| crate::state::related::of(&item, cx)) else { return div().into_any_element() };
        let p = *Palette::get(cx);
        let words = self.item(self.id, cx).map(|i| crate::state::related::words(i.title(), 3).join(", ")).unwrap_or_default();
        div()
            .mx(px(12.))
            .mb(px(8.))
            .p(px(14.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .rounded(px(16.))
            .border_1()
            .border_color(p.border)
            .bg(gradient::panel(&p, 160.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(glyph(AppIcon::Thread, 15., p.lagoon))
                    .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child("Related discussions"))
                    .child(div().flex_1())
                    .child(div().text_xs().text_color(p.subtle).truncate().child(format!("Other stories about {words}"))),
            )
            .children(related.iter().map(|e| line(e, &p)))
            .into_any_element()
    }
}

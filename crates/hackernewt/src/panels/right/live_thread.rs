//! Over the Live activity feed, while a thread is open: how many of its
//! comments came in the last hour (or six hours, or day), with a button
//! that lists them in the thread, as its Latest button does (see
//! `state::latest`). Nothing shows when the thread has been quiet all day.

use gpui_kit::prelude::*;
use gpui_kit::{Context, Render, Subscription, Window, div, px};

use crate::state::latest::{self, SPANS};
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;
use crate::util::format::noun;

pub struct LiveThread {
    _subs: Vec<Subscription>,
}

impl LiveThread {
    pub fn new(cx: &mut Context<Self>) -> Self {
        // A new page, or new comments streaming in, can change the count.
        let subs = vec![cx.observe(&AppState::nav(cx), |_, _, cx| cx.notify()), cx.observe(&AppState::live(cx), |_, _, cx| cx.notify())];
        Self { _subs: subs }
    }
}

impl Render for LiveThread {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Route::Item(story) = AppState::nav(cx).read(cx).current().clone() else { return div() };
        let store = AppState::items(cx).read(cx);
        let Some((span, n)) = store.get(story).filter(|i| !i.kids.is_empty()).and_then(|root| latest::nearest(store, root, hn_cache::now())) else { return div() };
        let p = *Palette::get(cx);
        let said = format!("This thread: {n} {} in {}", noun(n, "comment", "comments"), SPANS[span].2);
        let show = pill("live-thread-latest", "Show", AppIcon::Clock, true, &p).h(px(24.)).on_click(move |_, _, cx| latest::want(story, span, cx));
        div().pb(px(8.)).child(
            div()
                .id("live-thread")
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(12.))
                .py(px(8.))
                .rounded(px(14.))
                .border_1()
                .border_color(gradient::with_alpha(p.ember, 0.45))
                .bg(gradient::panel(&p, 200.))
                .child(glyph(AppIcon::Clock, 14., p.ember))
                .child(div().flex_1().min_w_0().text_xs().font_weight(gpui_kit::FontWeight::MEDIUM).text_color(p.text).child(said))
                .child(show),
        )
    }
}

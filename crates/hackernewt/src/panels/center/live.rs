//! "Live activity" as a page: what was just posted on HN, stories and
//! comments alike, as conversation cards in one masonry. Comments stand on
//! their own here, without the post they answer. Updates come in every
//! second, so newer ones wait behind a pill instead of moving the page.

use std::collections::HashSet;

use gpui_kit::prelude::*;
use gpui_kit::{Context, Render, ScrollHandle, Subscription, Window, div, px};
use hn_api::{Item, ItemId};

use super::cards::{self, Shape};
use crate::state::batch::{Changed, on_media};
use crate::state::{AppState, Held, LiveEvent, prefs};
use crate::theme::Palette;
use crate::ui::live_dot::{live_dot, status_label};
use crate::ui::masonry::{Heights, Tile, fit, masonry};
use crate::ui::measure::Width;
use crate::ui::offline_note;
use crate::ui::pill::{floating, waiting_pill};

pub struct LiveView {
    held: Held<ItemId>,
    /// The posts on screen and the replies drawn under them.
    watched: HashSet<ItemId>,
    scroll: ScrollHandle,
    width: Width,
    heights: Heights,
    _subs: Vec<Subscription>,
}

impl LiveView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let live = AppState::live(cx);
        let mut subs = Vec::from(on_media(cx));
        subs.push(cx.observe(&live, |_, _, cx| cx.notify()));
        subs.push(cx.subscribe(&live, |this, live, event: &LiveEvent, cx| {
            if matches!(event, LiveEvent::Items(_)) {
                let latest = live.read(cx).recent.clone();
                if this.held.offer(&latest) {
                    this.ensure(cx);
                }
                cx.notify();
            }
        }));
        subs.push(cx.subscribe(&AppState::items(cx), |this, _, changed: &Changed<ItemId>, cx| {
            if changed.touches(&this.watched) {
                this.ensure(cx);
            }
        }));
        subs.push(cx.observe_global::<prefs::Prefs>(|this, cx| this.ensure(cx)));
        let held = Held::new(&live.read(cx).recent);
        let mut this = Self { held, watched: HashSet::new(), scroll: ScrollHandle::new(), width: Width::default(), heights: Heights::new(cx, |_, _| {}), _subs: subs };
        this.ensure(cx);
        this
    }

    fn ensure(&mut self, cx: &mut Context<Self>) {
        self.watched = cards::ensure(self.held.shown(), cx);
        cx.notify();
    }

    fn show_waiting(&mut self, cx: &mut Context<Self>) {
        let latest = AppState::live(cx).read(cx).recent.clone();
        self.held.take(&latest);
        self.ensure(cx);
        self.scroll.scroll_to_item(0);
    }
}

/// Worth a card: loaded, not deleted or dead, and with something to read.
fn readable(item: &Item) -> bool {
    item.is_visible() && (item.title.is_some() || item.text.is_some())
}

impl Render for LiveView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let status = AppState::live(cx).read(cx).items_status;
        let on = prefs::get(cx).live_activity;
        let shape = Shape::from_prefs(cx);
        let store = AppState::items(cx).read(cx);
        let tiles: Vec<Tile> = store
            .many(self.held.shown())
            .into_iter()
            .filter(readable)
            .filter(|i| !crate::state::filters::muted(i, cx))
            .map(|item| cards::tile("live-page", store, item, shape, &p))
            .collect();
        let count = tiles.len();
        let columns = fit(prefs::get(cx).columns, self.width.get() - 24., 10.);
        let waiting = if on { self.held.waiting() } else { 0 };
        let summary = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .px(px(16.))
            .h(px(36.))
            .border_b_1()
            .border_color(p.hairline)
            .text_xs()
            .text_color(p.subtle)
            .child(live_dot("live-page-live", status, &p))
            .child(format!("{} · {count} new stories and comments", status_label(status)));
        let body = div().p(px(12.)).relative().child(self.width.probe(cx.weak_entity(), |_, _| {})).map(|el| {
            if !on {
                el.child(div().p(px(8.)).text_sm().text_color(p.muted).child("Live activity is off. Turn it on in Settings → Data & sync."))
            } else if count == 0 {
                el.child(div().p(px(8.)).text_sm().text_color(p.muted).child(offline_note::waiting(status, "Listening for new stories and comments…", "New stories and comments")))
            } else {
                el.child(masonry(columns, 10., &self.heights, tiles, true))
            }
        });
        div().size_full().flex().flex_col().child(summary).child(
            div()
                .flex_1()
                .min_h_0()
                .relative()
                .child(div().id("live-scroll").size_full().overflow_y_scroll().track_scroll(&self.scroll).child(body))
                .child(crate::ui::scrollbar::overlay("live-page-scrollbar", &self.scroll))
                .when(waiting > 0, |el| el.child(floating(waiting_pill("live-waiting", waiting, "update", &p).on_click(cx.listener(|this, _, _, cx| this.show_waiting(cx)))))),
        )
    }
}

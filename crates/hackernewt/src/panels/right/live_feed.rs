//! Everything that changes on HN, as it happens (`/v0/updates/items`),
//! rendered as a social feed. The first batch shows at once; later ones
//! wait behind a "new updates" pill, so the list holds still while read. A
//! reply to a comment shows under that comment, two levels deep at most,
//! so it reads in context. The header opens the same stream as a page.
//!
//! Rows are virtualized; the view repaints only when a batch touches a
//! post it shows (or that post's parent, for "Replying to").

use std::collections::HashSet;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, Context, ListAlignment, ListOffset, ListState, Render, SharedString, Subscription, Window, div, ease_out_quint, list, px,
};
use hn_api::ItemId;

use crate::state::batch::{Changed, on_media};
use crate::state::{AppState, Held, LiveEvent, Route, prefs};
use crate::theme::{Palette, gradient};
use crate::ui::icons::AppIcon;
use crate::ui::live_dot::live_dot;
use crate::ui::offline_note;
use crate::ui::panel_header::PanelHeader;
use crate::ui::pill::{floating, waiting_pill};
use crate::ui::post::{Density, PostCard};

const KEEP: usize = 80;

pub struct LiveFeed {
    held: Held<ItemId>,
    ids: Vec<ItemId>,
    /// Posts and their parents: the only items this view cares about.
    watched: HashSet<ItemId>,
    rows: ListState,
    _subs: Vec<Subscription>,
}

impl LiveFeed {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let live = AppState::live(cx);
        let mut subs = Vec::from(on_media(cx));
        subs.extend([
            cx.subscribe(&live, |this, live, event: &LiveEvent, cx| {
                if let LiveEvent::Items(_) = event {
                    let latest = live.read(cx).recent.clone();
                    this.offer(&latest, cx);
                }
            }),
            cx.subscribe(&AppState::items(cx), |this, _, changed: &Changed<ItemId>, cx| {
                if changed.touches(&this.watched) {
                    this.ensure_parents(cx);
                }
            }),
            cx.observe(&live, |_, _, cx| cx.notify()),
            cx.observe_global::<prefs::Prefs>(|this, cx| {
                if !prefs::get(cx).live_activity {
                    this.held.clear();
                    this.ids.clear();
                    this.watched.clear();
                    this.rows.reset(0);
                }
                this.rows.remeasure_items(0..this.rows.item_count());
            }),
        ]);
        let rows = ListState::new(0, ListAlignment::Top, px(400.));
        let mut this = Self { held: Held::default(), ids: Vec::new(), watched: HashSet::new(), rows, _subs: subs };
        let latest = AppState::live(cx).read(cx).recent.clone();
        this.offer(&latest, cx);
        this
    }

    /// The stream changed: shown at once if nothing is yet, else counted
    /// for the pill.
    fn offer(&mut self, latest: &[ItemId], cx: &mut Context<Self>) {
        if !prefs::get(cx).live_activity {
            return;
        }
        if self.held.offer(latest) {
            self.show(cx);
        }
        cx.notify();
    }

    /// Show everything that waited, from the top.
    fn show_waiting(&mut self, cx: &mut Context<Self>) {
        let latest = AppState::live(cx).read(cx).recent.clone();
        self.held.take(&latest);
        self.show(cx);
        self.rows.scroll_to(ListOffset { item_ix: 0, offset_in_item: px(0.) });
    }

    fn show(&mut self, cx: &mut Context<Self>) {
        self.ids = self.held.shown().iter().take(KEEP).copied().collect();
        AppState::items(cx).update(cx, |store, cx| store.ensure(self.ids.clone(), cx));
        self.watched = self.ids.iter().copied().collect();
        self.rows.reset(self.ids.len());
        self.ensure_parents(cx);
    }

    /// Comments show "Replying to @author": load their parents too.
    fn ensure_parents(&mut self, cx: &mut Context<Self>) {
        let store = AppState::items(cx);
        let parents: Vec<ItemId> = store.read(cx).many(&self.ids).iter().filter_map(|i| i.parent).collect();
        self.watched.extend(parents.iter().copied());
        store.update(cx, |store, cx| store.ensure(parents, cx));
        self.rows.remeasure_items(0..self.rows.item_count());
        cx.notify();
    }

    fn row(&self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let p = *Palette::get(cx);
        let store = AppState::items(cx).read(cx);
        let Some(item) =
            self.ids.get(ix).and_then(|id| store.get(*id)).filter(|i| i.is_visible() && (i.title.is_some() || i.text.is_some()) && !crate::state::filters::muted(i, cx)).cloned()
        else {
            return div().h(px(1.)).into_any_element();
        };
        let parent = item.parent.and_then(|pid| store.get(pid)).cloned();
        let id = item.id;
        let body = match parent {
            // The comment it answers, then the reply nested under it.
            Some(parent) if parent.is_visible() && parent.title.is_none() => div()
                .border_b_1()
                .border_color(p.hairline)
                .child(PostCard::new(&format!("live-ctx-{id}"), parent).density(Density::Compact).no_divider().connector(true))
                .child(PostCard::new("live", item).density(Density::Compact).no_divider().follows(true)),
            parent => {
                let reply_to = parent.map(|parent| parent.author().to_string());
                div().child(PostCard::new("live", item).density(Density::Compact).reply_to(reply_to))
            }
        };
        div()
            .w_full()
            .child(body)
            .with_animation(SharedString::from(format!("live-in-{id}")), Animation::new(Duration::from_millis(600)).with_easing(ease_out_quint()), |el, t| {
                el.opacity(t).mt(px(-12. * (1. - t)))
            })
            .into_any_element()
    }
}

impl Render for LiveFeed {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let status = AppState::live(cx).read(cx).items_status;
        let count = self.ids.len();
        let view = cx.weak_entity();
        let rows = list(self.rows.clone(), move |ix, _, cx| view.update(cx, |this, cx| this.row(ix, cx)).unwrap_or_else(|_| div().into_any_element()));
        div()
            .size_full()
            .flex()
            .flex_col()
            .rounded(px(18.))
            .overflow_hidden()
            .bg(gradient::panel(&p, 200.))
            .border_1()
            .border_color(p.hairline)
            .child(
                PanelHeader::new(AppIcon::Pulse, "Live activity")
                    .opens(Route::Live)
                    .trailing(div().text_xs().text_color(p.subtle).child(format!("{count} updates")))
                    .trailing(live_dot("items-live", status, &p)),
            )
            .child(div().flex_1().min_h_0().map(|el| {
                if !prefs::get(cx).live_activity {
                    el.child(
                        div()
                            .p(px(16.))
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap(px(10.))
                            .text_sm()
                            .text_color(p.muted)
                            .child("Live activity is off, so new stories and comments don't stream in here.")
                            .child(
                                crate::ui::pill::pill("live-turn-on", "Turn on live activity", AppIcon::Pulse, true, &p)
                                    .on_click(|_, _, cx| prefs::update(cx, |p| p.live_activity = true)),
                            ),
                    )
                } else if count == 0 {
                    el.child(div().p(px(16.)).text_sm().text_color(p.muted).child(offline_note::waiting(
                        status,
                        "Listening for new stories and comments…",
                        "New stories and comments",
                    )))
                } else {
                    let waiting = self.held.waiting();
                    el.relative().child(rows.size_full()).child(crate::ui::scrollbar::overlay("live-scrollbar", &self.rows)).when(waiting > 0, |el| {
                        el.child(floating(waiting_pill("live-feed-waiting", waiting, "update", &p).on_click(cx.listener(|this, _, _, cx| this.show_waiting(cx)))))
                    })
                }
            }))
    }
}

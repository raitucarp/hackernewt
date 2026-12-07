//! "Profile Updates" as a page: every recently changed profile as a card
//! (banner, avatar, karma, submissions, joined, about) in a masonry. The
//! list changes all the time, so newer profiles wait behind a pill. A bar
//! filters them (people you know, with an about, new accounts) and sorts
//! them (latest, karma, account age).

use gpui_kit::prelude::*;
use gpui_kit::{Context, Render, ScrollHandle, Subscription, Window, div, px};

use super::profiles_bar;
use crate::state::batch::on_media;
use crate::state::{AppState, Held, LiveEvent, people, prefs};
use crate::theme::Palette;
use crate::ui::live_dot::{live_dot, status_label};
use crate::ui::masonry::{Heights, Key, Tile, fit, masonry};
use crate::ui::measure::Width;
use crate::ui::pill::{floating, waiting_pill};
use crate::ui::user_card::UserCard;

pub struct ProfilesView {
    held: Held<String>,
    scroll: ScrollHandle,
    width: Width,
    heights: Heights,
    _subs: Vec<Subscription>,
}

impl ProfilesView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let live = AppState::live(cx);
        let mut subs = Vec::from(on_media(cx));
        subs.push(cx.observe(&live, |_, _, cx| cx.notify()));
        subs.push(cx.subscribe(&live, |this, live, event: &LiveEvent, cx| {
            if matches!(event, LiveEvent::Profiles) {
                let latest = live.read(cx).profiles.clone();
                if this.held.offer(&latest) {
                    this.ensure(cx);
                }
                cx.notify();
            }
        }));
        let held = Held::new(&live.read(cx).profiles);
        let mut this = Self { held, scroll: ScrollHandle::new(), width: Width::default(), heights: Heights::new(cx, |_, _| {}), _subs: subs };
        this.ensure(cx);
        this
    }

    /// Load the profiles on screen (the live list only refreshes known ones).
    fn ensure(&mut self, cx: &mut Context<Self>) {
        let names = self.held.shown().to_vec();
        AppState::users(cx).update(cx, |store, cx| names.iter().for_each(|name| store.ensure_user(name, cx)));
    }

    fn show_waiting(&mut self, cx: &mut Context<Self>) {
        let latest = AppState::live(cx).read(cx).profiles.clone();
        self.held.take(&latest);
        self.ensure(cx);
        self.scroll.scroll_to_item(0);
        cx.notify();
    }
}

/// Rough card height in lines: banner, face, name, stats, a few of about.
fn estimate(name: &str, cx: &gpui_kit::App) -> usize {
    let about = AppState::users(cx).read(cx).user(name).and_then(|u| u.about.as_deref()).map_or(0, |a| crate::util::html_cache::prepared(a).weight.min(4));
    11 + about
}

impl Render for ProfilesView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let status = AppState::live(cx).read(cx).profiles_status;
        let all = self.held.shown().to_vec();
        let (circles, now, chosen) = (people::Circles::of(cx), hn_cache::now(), prefs::get(cx).people);
        let users = AppState::users(cx).read(cx);
        let names = people::arrange(&all, |n| users.user(n), &circles, chosen, now);
        let bar = profiles_bar::bar(&all, |n| users.user(n), &circles, now, &p, cx);
        let tiles: Vec<Tile> = names.iter().map(|name| Tile::new(Key::user(name), estimate(name, cx), UserCard::new(name.clone().into()).fill())).collect();
        let columns = fit(prefs::get(cx).columns.max(3), self.width.get() - 24., 10.);
        let waiting = self.held.waiting();
        let count = if names.len() == all.len() {
            format!("{} profiles changed lately", all.len())
        } else {
            format!("{} of {} profiles changed lately", names.len(), all.len())
        };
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
            .child(live_dot("profiles-page-live", status, &p))
            .child(format!("{} · {count}", status_label(status)));
        let body = div().p(px(12.)).relative().child(self.width.probe(cx.weak_entity(), |_, _| {})).map(|el| {
            if names.is_empty() {
                let show = if all.is_empty() { people::Show::Everyone } else { chosen.show };
                el.child(div().p(px(8.)).max_w(px(560.)).text_sm().text_color(p.muted).child(show.empty()))
            } else {
                // Leveling places the tallest cards first; a chosen order must read in order.
                el.child(masonry(columns, 10., &self.heights, tiles, chosen.sort == people::Sort::Latest))
            }
        });
        div().size_full().flex().flex_col().child(summary).child(bar).child(
            div()
                .flex_1()
                .min_h_0()
                .relative()
                .child(div().id("profiles-scroll").size_full().overflow_y_scroll().track_scroll(&self.scroll).child(body))
                .child(crate::ui::scrollbar::overlay("profiles-scrollbar", &self.scroll))
                .when(waiting > 0, |el| el.child(floating(waiting_pill("profiles-waiting", waiting, "profile", &p).on_click(cx.listener(|this, _, _, cx| this.show_waiting(cx)))))),
        )
    }
}

//! Center column: the routed view (feed, thread, profile, domain, saved, inbox or settings) under a header
//! with back navigation. It owns keyboard focus for reading: j/k, Enter,
//! o and n/p go to whichever feed or thread is showing.

mod ancestry;
mod cards;
mod composer;
mod domain;
mod domain_header;
mod feed;
mod feed_header;
mod feed_nav;
mod feed_rows;
mod feed_story;
mod inbox;
mod profile;
mod reply_chain;
mod saved;
mod saved_bar;
mod settings;
mod thread;
mod thread_keys;
mod thread_replies;

use std::collections::HashMap;

use gpui_kit::prelude::*;
use gpui_kit::{AnyView, Context, Entity, FocusHandle, MouseButton, Render, SharedString, Subscription, Window, div, px};
use hn_api::StoryList;

use crate::keys::{self, NextPage, OpenLink, OpenSelected, PrevPage, SelectNext, SelectPrev};
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use domain::DomainView;
use feed::FeedView;
use inbox::InboxView;
use profile::ProfileView;
use saved::SavedView;
use settings::SettingsView;
use thread::ThreadView;

/// The routed view, kept typed so key actions can reach it.
enum Current {
    Feed(Entity<FeedView>),
    Thread(Entity<ThreadView>),
    Other,
}

pub struct CenterPanel {
    feeds: HashMap<StoryList, Entity<FeedView>>,
    view: AnyView,
    current: Current,
    focus: FocusHandle,
    title: SharedString,
    /// Repaints the header when the shown feed's status or ranking changes.
    _feed: Option<Subscription>,
    _nav: Subscription,
}

impl CenterPanel {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let nav = AppState::nav(cx);
        let sub = cx.observe_in(&nav, window, |this, _, window, cx| this.sync(window, cx));
        let feed = cx.new(|cx| FeedView::new(StoryList::Top, cx));
        let mut feeds = HashMap::new();
        feeds.insert(StoryList::Top, feed.clone());
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let current = Current::Feed(feed.clone());
        let watch = cx.observe(&feed, |_, _, cx| cx.notify());
        Self { feeds, view: feed.into(), current, focus, title: StoryList::Top.label().into(), _feed: Some(watch), _nav: sub }
    }

    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let route = AppState::nav(cx).read(cx).current().clone();
        let (current, view, title): (Current, AnyView, SharedString) = match route {
            Route::Feed(list) => {
                let feed = self.feeds.entry(list).or_insert_with(|| cx.new(|cx| FeedView::new(list, cx))).clone();
                (Current::Feed(feed.clone()), feed.into(), list.label().into())
            }
            Route::Item(id) => {
                let thread = cx.new(|cx| ThreadView::new(id, window, cx));
                (Current::Thread(thread.clone()), thread.into(), "Thread".into())
            }
            Route::User(name) => (Current::Other, cx.new(|cx| ProfileView::new(name.clone(), cx)).into(), format!("@{name}").into()),
            Route::Domain(domain) => (Current::Other, cx.new(|cx| DomainView::new(domain.clone(), cx)).into(), domain.into()),
            Route::Saved(filter) => (Current::Other, cx.new(|cx| SavedView::new(filter.clone(), cx)).into(), "Saved".into()),
            Route::Inbox => (Current::Other, cx.new(InboxView::new).into(), "Inbox".into()),
            Route::Settings => (Current::Other, cx.new(|cx| SettingsView::new(window, cx)).into(), "Settings".into()),
        };
        self._feed = match &current {
            Current::Feed(feed) => Some(cx.observe(feed, |_, _, cx| cx.notify())),
            _ => None,
        };
        self.current = current;
        self.view = view;
        self.title = title;
        if !matches!(self.current, Current::Other) {
            self.focus.focus(window, cx);
        }
        cx.notify();
    }

    fn select(&mut self, delta: isize, cx: &mut Context<Self>) {
        match &self.current {
            Current::Feed(feed) => feed.update(cx, |feed, cx| feed.select(delta, cx)),
            Current::Thread(thread) => thread.update(cx, |thread, cx| thread.select(delta, cx)),
            Current::Other => {}
        }
    }

    fn open(&mut self, link: bool, cx: &mut Context<Self>) {
        match &self.current {
            Current::Feed(feed) if link => feed.update(cx, |feed, cx| feed.open_link(cx)),
            Current::Feed(feed) => feed.update(cx, |feed, cx| feed.open_selected(cx)),
            Current::Thread(thread) if link => thread.update(cx, |thread, cx| thread.open_link(cx)),
            Current::Thread(thread) => thread.update(cx, |thread, cx| thread.open_selected(cx)),
            Current::Other => {}
        }
    }

    fn page(&mut self, delta: isize, cx: &mut Context<Self>) {
        if let Current::Feed(feed) = &self.current {
            feed.update(cx, |feed, cx| feed.page_by(delta, cx));
        }
    }
}

impl Render for CenterPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let can_back = AppState::nav(cx).read(cx).can_go_back();
        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .h(px(52.))
            .px(px(14.))
            .border_b_1()
            .border_color(p.hairline)
            .when(can_back, |el| {
                el.child(
                    div()
                        .id("center-back")
                        .size(px(32.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .cursor_pointer()
                        .hover(|el| el.bg(p.surface_hover))
                        .on_click(|_, _, cx| AppState::nav(cx).update(cx, |nav, cx| nav.back(cx)))
                        .child(glyph(AppIcon::Back, 16., p.text)),
                )
            })
            .child(div().text_lg().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child(self.title.clone()))
            .map(|el| match &self.current {
                Current::Feed(feed) => {
                    let (pill, status) = feed_header::extras(feed, &p, cx);
                    el.child(div().flex_1().flex().justify_center().children(pill)).child(status)
                }
                _ => el,
            });
        // Reading keys only while the panel itself has focus, so typing in
        // a reply box or a settings field is never hijacked.
        let reading = !matches!(self.current, Current::Other) && self.focus.is_focused(window);
        div()
            .track_focus(&self.focus)
            .when(reading, |el| el.key_context(keys::READER))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    if !this.focus.contains_focused(window, cx) {
                        this.focus.focus(window, cx);
                    }
                }),
            )
            .on_action(cx.listener(|this, _: &SelectNext, _, cx| this.select(1, cx)))
            .on_action(cx.listener(|this, _: &SelectPrev, _, cx| this.select(-1, cx)))
            .on_action(cx.listener(|this, _: &OpenSelected, _, cx| this.open(false, cx)))
            .on_action(cx.listener(|this, _: &OpenLink, _, cx| this.open(true, cx)))
            .on_action(cx.listener(|this, _: &NextPage, _, cx| this.page(1, cx)))
            .on_action(cx.listener(|this, _: &PrevPage, _, cx| this.page(-1, cx)))
            .size_full()
            .flex()
            .flex_col()
            .rounded(px(18.))
            .overflow_hidden()
            .bg(gradient::panel(&p, 180.))
            .border_1()
            .border_color(p.hairline)
            .child(header)
            .child(div().flex_1().min_h_0().child(self.view.clone()))
    }
}

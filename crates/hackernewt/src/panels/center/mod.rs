//! Center column: the routed view (feed, Rising, Watching, thread, profile, domain, saved, inbox, live pages or settings) under a header
//! with back navigation. It owns keyboard focus for reading: j/k, Enter,
//! o and n/p go to whichever feed or thread is showing.

mod ancestry;
mod boards;
mod card_nav;
mod cards;
mod composer;
mod current;
mod domain;
mod domain_header;
mod feed;
mod feed_compact;
mod feed_header;
mod feed_nav;
mod feed_read;
mod feed_rows;
mod feed_story;
mod following;
mod following_parts;
mod header;
mod inbox;
mod live;
mod profile;
mod profile_header;
mod profiles;
mod profiles_bar;
mod reply_chain;
mod rising;
mod rising_header;
mod rising_nav;
mod save_key;
mod saved;
mod saved_bar;
mod saved_export;
mod saved_find;
mod saved_import;
mod saved_note;
pub(crate) mod settings;
mod submit;
mod submit_form;
mod thread;
mod thread_article;
mod thread_collapse;
mod thread_find;
mod thread_find_rows;
mod thread_keys;
mod thread_new;
mod thread_next;
mod thread_order;
mod thread_poster;
mod thread_replies;
mod thread_rows;
mod thread_sticky;
mod thread_tree;
mod watching;
mod watching_header;

pub(crate) use settings::tab_meta;

use std::collections::HashMap;

use gpui_kit::prelude::*;
use gpui_kit::{AnyView, Context, Entity, FocusHandle, MouseButton, Render, SharedString, Subscription, Window, div, px};
use hn_api::StoryList;

use crate::keys::{self, FindInThread, NextPage, OpenLink, OpenSelected, PrevPage, SaveSelected, SelectFirst, SelectLast, SelectNext, SelectPrev, ToggleReader, ToggleReplies};
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use current::Current;
use domain::DomainView;
use feed::FeedView;
use inbox::InboxView;
use live::LiveView;
use profile::ProfileView;
use profiles::ProfilesView;
use saved::SavedView;
use settings::SettingsView;
use thread::ThreadView;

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
        let mut this = Self { feeds, view: feed.into(), current, focus, title: StoryList::Top.label().into(), _feed: Some(watch), _nav: sub };
        // The route may already point elsewhere (demo mode opens one).
        if AppState::nav(cx).read(cx).current() != &Route::Feed(StoryList::Top) {
            this.sync(window, cx);
        }
        this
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
            Route::Saved(filter) => (Current::Other, cx.new(|cx| SavedView::new(filter.clone(), window, cx)).into(), "Saved".into()),
            Route::Inbox => (Current::Other, cx.new(InboxView::new).into(), "Inbox".into()),
            Route::Profiles => (Current::Other, cx.new(ProfilesView::new).into(), "Profile Updates".into()),
            Route::Live => (Current::Other, cx.new(LiveView::new).into(), "Live activity".into()),
            Route::Following => (Current::Other, cx.new(following::FollowingView::new).into(), "Following".into()),
            Route::Rising => {
                let rising = cx.new(rising::RisingView::new);
                (Current::Rising(rising.clone()), rising.into(), "Rising".into())
            }
            Route::Watching => {
                let page = cx.new(watching::WatchingView::new);
                (Current::Watching(page.clone()), page.into(), "Watching".into())
            }
            Route::Submit => (Current::Other, cx.new(|cx| submit::SubmitView::new(window, cx)).into(), "Submit a story".into()),
            Route::Settings => (Current::Other, cx.new(|cx| SettingsView::new(window, cx)).into(), "Settings".into()),
        };
        self._feed = match &current {
            Current::Feed(feed) => Some(cx.observe(feed, |_, _, cx| cx.notify())),
            _ => None,
        };
        self.current = current;
        self.view = view;
        self.title = title;
        if self.current.reads() {
            self.focus.focus(window, cx);
        }
        cx.notify();
    }
}

impl Render for CenterPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let feed = self.current.feed().cloned();
        let header = header::bar(self.title.clone(), feed.as_ref(), &p, cx);
        // Reading keys only while the panel itself has focus, so typing in
        // a reply box or a settings field is never hijacked.
        let reading = self.current.reads() && self.focus.is_focused(window);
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
            .on_action(cx.listener(|this, _: &SelectNext, _, cx| this.current.select(1, cx)))
            .on_action(cx.listener(|this, _: &SelectFirst, _, cx| this.current.select(-current::EDGE, cx)))
            .on_action(cx.listener(|this, _: &SelectLast, _, cx| this.current.select(current::EDGE, cx)))
            .on_action(cx.listener(|this, _: &SelectPrev, _, cx| this.current.select(-1, cx)))
            .on_action(cx.listener(|this, _: &OpenSelected, _, cx| this.current.open(false, cx)))
            .on_action(cx.listener(|this, _: &OpenLink, _, cx| this.current.open(true, cx)))
            .on_action(cx.listener(|this, _: &SaveSelected, window, cx| this.current.save_selected(window, cx)))
            .on_action(cx.listener(|this, _: &ToggleReader, _, cx| this.current.reader(cx)))
            .on_action(cx.listener(|this, _: &ToggleReplies, window, cx| this.current.collapse(window, cx)))
            .on_action(cx.listener(|this, _: &NextPage, _, cx| this.current.page(1, cx)))
            .on_action(cx.listener(|this, _: &PrevPage, _, cx| this.current.page(-1, cx)))
            .on_action(cx.listener(|this, _: &FindInThread, window, cx| this.current.find(window, cx)))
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

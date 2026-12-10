//! Center column: the routed page under a header with back navigation, thread tabs, and split view. It owns keyboard focus
//! for reading: j/k, Enter, o and n/p go to whichever feed or thread is showing.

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
mod feed_hidden;
mod feed_nav;
mod feed_points;
mod feed_read;
mod feed_rows;
mod feed_story;
mod following;
mod following_parts;
mod header;
mod history;
mod history_rows;
mod inbox;
mod live;
mod profile;
mod profile_header;
mod profile_states;
mod profiles;
mod profiles_bar;
mod reply_chain;
mod rising;
mod rising_header;
mod rising_nav;
mod routes;
mod save_key;
mod saved;
mod saved_bar;
mod saved_export;
mod saved_find;
mod saved_import;
mod saved_note;
pub(crate) mod settings;
pub(crate) mod split;
mod submit;
mod submit_form;
pub(crate) mod tabs;
mod thread;
mod thread_article;
mod thread_collapse;
mod thread_failed;
mod thread_find;
mod thread_find_rows;
mod thread_keys;
mod thread_new;
mod thread_next;
mod thread_order;
mod thread_poster;
mod thread_replies;
mod thread_resume;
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
use feed::FeedView;

pub struct CenterPanel {
    feeds: HashMap<StoryList, Entity<FeedView>>,
    /// Recent pages, oldest first, for Back and Forward (see `routes`).
    kept: Vec<(Route, routes::Page)>,
    view: AnyView,
    current: Current,
    /// Split view: the thread shown beside the list (see `split`).
    side: Option<(hn_api::ItemId, routes::Page)>,
    focus: FocusHandle,
    title: SharedString,
    /// Repaints the header when the shown feed's status or ranking changes.
    _feed: Option<Subscription>,
    _nav: Subscription,
    _prefs: Subscription,
}

impl CenterPanel {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let nav = AppState::nav(cx);
        let sub = cx.observe_in(&nav, window, |this, _, window, cx| this.sync(window, cx));
        let prefs = split::watch(window, cx);
        let feed = cx.new(|cx| FeedView::new(StoryList::Top, cx));
        let mut feeds = HashMap::new();
        feeds.insert(StoryList::Top, feed.clone());
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let current = Current::Feed(feed.clone());
        let watch = cx.observe(&feed, |_, _, cx| cx.notify());
        let title = StoryList::Top.label().into();
        let mut this = Self { feeds, kept: Vec::new(), view: feed.into(), current, side: None, focus, title, _feed: Some(watch), _nav: sub, _prefs: prefs };
        // The route may already point elsewhere (demo mode opens one).
        if AppState::nav(cx).read(cx).current() != &Route::Feed(StoryList::Top) {
            this.sync(window, cx);
        }
        this
    }

    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let nav = AppState::nav(cx).read(cx);
        let (route, root, returning) = (nav.current().clone(), nav.root().clone(), nav.returning());
        if let Route::Item(id) = route {
            crate::state::tabs::opened(id, cx);
        }
        self.side = self.split_for(&route, window, cx);
        // Beside a thread, the list it was opened from stays as it was.
        let (shown, reuse) = if self.side.is_some() { (root, true) } else { (route, returning) };
        let (current, view, title) = self.view_for(shown, reuse, window, cx);
        self._feed = match &current {
            Current::Feed(feed) => Some(cx.observe(feed, |_, _, cx| cx.notify())),
            _ => None,
        };
        self.current = current;
        self.view = view;
        self.title = title;
        // Every page takes the keys, so Esc, / and 1–8 work everywhere.
        self.focus.focus(window, cx);
        cx.notify();
    }
}

impl CenterPanel {
    /// Give the reading keys back to this panel.
    pub fn focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        cx.notify();
    }
}

impl Render for CenterPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let feed = self.current.feed().cloned();
        let header = header::bar(self.title.clone(), feed.as_ref(), &p, cx);
        let strip = tabs::strip(&p, cx);
        let content = match &self.side {
            Some((id, (_, thread, _))) => split::panes(self.view.clone(), thread.clone(), *id, &p, cx),
            None => self.view.clone().into_any_element(),
        };
        // The keys only while the panel itself has focus, so typing in a
        // reply box or a settings field is never hijacked. On pages without
        // a selection (Settings, a profile) j/k simply do nothing.
        let reading = self.focus.is_focused(window);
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
            .on_action(cx.listener(|this, _: &FindInThread, window, cx| this.side.as_ref().map_or(&this.current, |(_, (side, _, _))| side).find(window, cx)))
            .size_full()
            .flex()
            .flex_col()
            .rounded(px(18.))
            .overflow_hidden()
            .bg(gradient::panel(&p, 180.))
            .border_1()
            .border_color(p.hairline)
            .child(header)
            .children(strip)
            .child(div().flex_1().min_h_0().child(content))
    }
}

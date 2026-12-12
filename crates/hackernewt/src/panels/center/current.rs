//! The routed view, kept typed so the reading keys (j/k, Enter, o, n/p)
//! can reach whichever feed, thread or card page is showing.

use gpui_kit::{App, Entity};

use super::feed::FeedView;
use super::history::HistoryView;
use super::rising::RisingView;
use super::saved::SavedView;
use super::stories::StoriesView;
use super::thread::ThreadView;
use super::watching::WatchingView;

#[derive(Clone)]
pub(super) enum Current {
    Feed(Entity<FeedView>),
    History(Entity<HistoryView>),
    Thread(Entity<ThreadView>),
    Rising(Entity<RisingView>),
    Watching(Entity<WatchingView>),
    Stories(Entity<StoriesView>),
    Saved(Entity<SavedView>),
    Other,
}

/// A step past either end: Home and End select by it, and it clamps to
/// the first or last.
pub const EDGE: isize = 1 << 20;

impl Current {
    pub fn feed(&self) -> Option<&Entity<FeedView>> {
        match self {
            Current::Feed(feed) => Some(feed),
            _ => None,
        }
    }

    /// Move the selection by `delta`.
    pub fn select(&self, delta: isize, cx: &mut App) {
        match self {
            Current::Feed(feed) => feed.update(cx, |feed, cx| feed.select(delta, cx)),
            Current::Thread(thread) => thread.update(cx, |thread, cx| thread.select(delta, cx)),
            Current::Rising(rising) => rising.update(cx, |rising, cx| rising.select(delta, cx)),
            Current::Watching(page) => page.update(cx, |page, cx| page.select(delta, cx)),
            Current::History(page) => page.update(cx, |page, cx| page.select(delta, cx)),
            Current::Stories(page) => page.update(cx, |page, cx| page.select(delta, cx)),
            Current::Saved(page) => page.update(cx, |page, cx| page.select(delta, cx)),
            Current::Other => {}
        }
    }

    /// Open the selection, or with `link` its link in the browser.
    pub fn open(&self, link: bool, cx: &mut App) {
        match self {
            Current::Feed(feed) if link => feed.update(cx, |feed, cx| feed.open_link(cx)),
            Current::Feed(feed) => feed.update(cx, |feed, cx| feed.open_selected(cx)),
            Current::Thread(thread) if link => thread.update(cx, |thread, cx| thread.open_link(cx)),
            Current::Thread(thread) => thread.update(cx, |thread, cx| thread.open_selected(cx)),
            Current::Rising(rising) if link => rising.update(cx, |rising, cx| rising.open_link(cx)),
            Current::Rising(rising) => rising.update(cx, |rising, cx| rising.open_selected(cx)),
            Current::Watching(page) if link => page.update(cx, |page, cx| page.open_link(cx)),
            Current::Watching(page) => page.update(cx, |page, cx| page.open_selected(cx)),
            Current::History(page) if link => page.update(cx, |page, cx| page.open_link(cx)),
            Current::History(page) => page.update(cx, |page, cx| page.open_selected(cx)),
            Current::Stories(page) if link => page.update(cx, |page, cx| page.open_link(cx)),
            Current::Stories(page) => page.update(cx, |page, cx| page.open_selected(cx)),
            Current::Saved(page) if link => page.update(cx, |page, cx| page.open_link(cx)),
            Current::Saved(page) => page.update(cx, |page, cx| page.open_selected(cx)),
            Current::Other => {}
        }
    }

    /// R: reading mode on or off, in a thread.
    pub fn reader(&self, cx: &mut App) {
        if let Current::Thread(thread) = self {
            thread.update(cx, |thread, cx| thread.toggle_reader(cx));
        }
    }

    /// C: collapse or expand the thread's replies, if one is showing.
    pub fn collapse(&self, window: &mut gpui_kit::Window, cx: &mut App) {
        if let Current::Thread(thread) = self {
            thread.update(cx, |thread, cx| thread.toggle_collapse(window, cx));
        }
    }

    /// Ctrl+F: find in the thread, if one is showing.
    pub fn find(&self, window: &mut gpui_kit::Window, cx: &mut App) {
        if let Current::Thread(thread) = self {
            thread.update(cx, |thread, cx| thread.open_find(window, cx));
        }
    }

    /// n/p: turn a feed's page; in a thread, step through new comments.
    pub fn page(&self, delta: isize, cx: &mut App) {
        match self {
            Current::Feed(feed) => feed.update(cx, |feed, cx| feed.page_by(delta, cx)),
            Current::Thread(thread) => thread.update(cx, |thread, cx| thread.step_new(delta, cx)),
            _ => {}
        }
    }
}

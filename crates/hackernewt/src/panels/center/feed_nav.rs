//! Keyboard reading in the feed: j/k move a selection that scrolls its
//! story to the top, Enter opens the thread, o the link, n/p the page.

use gpui_kit::{Context, ListOffset, px};
use hn_api::Item;

use super::feed::FeedView;
use crate::state::{AppState, Route, reading};

impl FeedView {
    /// Bring story `ix` of this page to the top.
    pub(super) fn scroll_to_story(&mut self, ix: usize) {
        self.rows.scroll_to(ListOffset { item_ix: ix, offset_in_item: px(0.) });
    }

    /// Move the keyboard selection by `delta` stories and bring it into view.
    pub fn select(&mut self, delta: isize, cx: &mut Context<Self>) {
        let store = AppState::items(cx).read(cx);
        // Muted and hidden read stories take no room on the page, so the selection skips them.
        let ids: Vec<_> =
            self.page_ids().into_iter().filter(|id| store.get(*id).is_none_or(|s| !crate::state::filters::muted(s, cx) && !super::feed_read::hides(self, s, cx))).collect();
        if ids.is_empty() {
            return;
        }
        let next = match self.selected.and_then(|id| ids.iter().position(|i| *i == id)) {
            Some(at) => (at as isize + delta).clamp(0, ids.len() as isize - 1) as usize,
            // End with nothing selected goes to the last.
            None if delta > 1 => ids.len() - 1,
            None => 0,
        };
        self.selected = Some(ids[next]);
        self.scroll_to_story(next);
        cx.notify();
    }

    pub fn page_by(&mut self, delta: isize, cx: &mut Context<Self>) {
        let page = (self.page as isize + delta).clamp(0, self.pages() as isize - 1) as usize;
        if page != self.page {
            self.set_page(page, cx);
        }
    }

    pub(super) fn selected_story(&self, cx: &Context<Self>) -> Option<Item> {
        AppState::items(cx).read(cx).get(self.selected?).cloned()
    }

    pub fn open_selected(&mut self, cx: &mut Context<Self>) {
        if let Some(story) = self.selected_story(cx) {
            AppState::go(Route::Item(story.id), cx);
        }
    }

    /// Open the selected story's link (or its HN page) in the browser.
    pub fn open_link(&mut self, cx: &mut Context<Self>) {
        if let Some(story) = self.selected_story(cx) {
            reading::mark_read(&story, cx);
            crate::util::browser::open(&story.link(), cx);
        }
    }
}

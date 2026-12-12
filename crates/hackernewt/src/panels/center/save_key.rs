//! `s` while reading: save the selected story to Saved, or take it out of
//! your collections, like its bookmark button. In a thread it's the
//! selected parent or reply, or the post the thread opened on. A message
//! says what happened.

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Window};
use hn_api::ItemId;

use super::current::Current;
use super::thread::{Row, ThreadView};
use crate::state::AppState;

impl ThreadView {
    /// The selected parent, match or reply; else the post opened.
    fn selected_id(&self) -> ItemId {
        if let Some(id) = self.picked {
            return id;
        }
        match self.selected.and_then(|ix| self.rows.get(ix)).map(|r| r.0) {
            Some(Row::Ancestor(id) | Row::Match(id)) => id,
            _ => self.id,
        }
    }
}

impl Current {
    /// What `s` would save here.
    pub(super) fn selected(&self, cx: &App) -> Option<ItemId> {
        match self {
            Current::Feed(feed) => feed.read(cx).selected,
            Current::Thread(thread) => Some(thread.read(cx).selected_id()),
            Current::Rising(rising) => rising.read(cx).nav.selected,
            Current::Watching(page) => page.read(cx).nav.selected,
            Current::History(page) => page.read(cx).nav.selected,
            Current::Stories(page) => page.read(cx).nav.selected,
            Current::Saved(page) => page.read(cx).nav.selected,
            Current::Other => None,
        }
    }

    /// Save or unsave the selection and say so.
    pub fn save_selected(&self, window: &mut Window, cx: &mut App) {
        let Some(id) = self.selected(cx) else {
            window.push_notification("Select a story with j or k first", cx);
            return;
        };
        let Some(item) = AppState::items(cx).read(cx).get(id).cloned() else { return };
        crate::ui::save_menu::bookmark(&item, window, cx);
    }
}

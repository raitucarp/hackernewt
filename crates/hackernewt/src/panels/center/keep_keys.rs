//! Keys that keep something for later while reading. Shift+Z snoozes the
//! selected story until tomorrow, or the story a selected comment is
//! under; in a thread with nothing selected, the thread's own story. It
//! leaves the feeds at once; the message says so and offers Undo, which
//! wakes it again. Shift+H opens "Highlight a passage…" for the selected
//! comment, or the story's own text, as its menu would.

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Window};

use super::current::Current;
use crate::state::{AppState, snooze};

impl Current {
    pub fn snooze_selected(&self, window: &mut Window, cx: &mut App) {
        let Some(id) = self.selected(cx) else {
            window.push_notification("Select a story with j or k first", cx);
            return;
        };
        let Some(story) = AppState::items(cx).read(cx).story_of(id).cloned() else { return };
        let said = snooze::snooze(&story, 1, cx);
        let (title, id) = (story.title().to_string(), story.id);
        crate::ui::undo::offer(format!("{said}: “{title}”"), move |_, cx| snooze::wake(id, cx), window, cx);
    }

    pub fn highlight_selected(&self, window: &mut Window, cx: &mut App) {
        let item = self.selected(cx).and_then(|id| AppState::items(cx).read(cx).get(id).cloned());
        match item.filter(|i| i.text.as_deref().is_some_and(|t| !t.trim().is_empty())) {
            Some(item) => crate::ui::highlight_picker::for_item(&item, window, cx),
            None => window.push_notification("Select a comment with j or k to highlight a passage of it", cx),
        }
    }
}

//! Filling the find bar from elsewhere: the word At a glance asked for
//! (see `state::find_word`), or demo mode's `--find`.

use gpui_kit::{Context, Window};

use super::super::thread::ThreadView;
use crate::state::find_word;

impl ThreadView {
    /// Open the find bar with `text` in it.
    pub(in crate::panels::center) fn find_text(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        self.open_find(window, cx);
        if let Some(find) = self.find.as_mut() {
            if let Some(input) = &find.input {
                input.update(cx, |input, cx| input.set_value(text.clone(), window, cx));
            }
            find.query = text.to_ascii_lowercase();
            find.jump = true;
        }
        self.sync(None, cx);
    }

    /// Find the word waiting for this thread, if one is.
    pub(in crate::panels::center) fn find_wanted(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if find_word::waiting(self.id, cx)
            && let Some(word) = find_word::take(cx)
        {
            self.find_text(word, window, cx);
        }
    }
}

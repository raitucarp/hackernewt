//! Shift+R while reading: reply to the selected story or comment. The
//! thread opens on it, or stays when it's the post on screen, and the reply
//! box under it comes into view with the cursor in it. Signed out, the box
//! offers to sign in instead, and a message says so.

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Window};

use super::composer;
use super::current::Current;
use super::thread::{Row, ThreadView};
use crate::state::{AppState, Route, account};

impl ThreadView {
    /// Scroll the reply box into view, when a reply to this post was asked for.
    pub(super) fn reveal_composer(&mut self, cx: &App) {
        if composer::wanted(cx) != Some(self.id) {
            return;
        }
        if let Some(ix) = self.rows.iter().position(|(row, _)| *row == Row::Composer) {
            self.list.scroll_to_reveal_item(ix);
        }
    }
}

impl Current {
    /// Reply to what's selected: open its thread at the reply box.
    pub fn reply(&self, window: &mut Window, cx: &mut App) {
        let Some(id) = self.selected(cx) else {
            window.push_notification("Select a story or comment with j or k first", cx);
            return;
        };
        composer::want(id, cx);
        match self {
            Current::Thread(thread) if thread.read(cx).id == id => {
                let composer = thread.read(cx).composer.clone();
                thread.update(cx, |thread, cx| {
                    thread.reveal_composer(cx);
                    cx.notify();
                });
                composer.update(cx, |_, cx| cx.notify());
            }
            _ => AppState::go(Route::Item(id), cx),
        }
        if account::user(cx).is_none() {
            window.push_notification("Sign in to Hacker News to reply", cx);
        }
    }
}

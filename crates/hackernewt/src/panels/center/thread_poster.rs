//! The poster's comments: in a story's thread, list every comment by the
//! person who posted it, each with the replies leading to it, in the find
//! list (see `thread_find`). Useful on Ask HN and Show HN, where the author
//! answers questions further down.

use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, Stateful};

use super::thread::ThreadView;
use super::thread_find::Find;
use crate::state::AppState;
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

impl ThreadView {
    /// Whether the poster's comments are listed.
    pub(super) fn showing_poster(&self) -> bool {
        self.find.as_ref().is_some_and(|f| f.by.is_some())
    }

    /// Who posted the story, when this thread is a story's.
    fn poster(&self, cx: &Context<Self>) -> Option<String> {
        self.item(self.id, cx).filter(|i| i.title.is_some()).and(AppState::items(cx).read(cx).poster(self.id))
    }

    /// List the poster's comments, or go back to the thread.
    pub fn toggle_poster(&mut self, cx: &mut Context<Self>) {
        if self.showing_poster() {
            self.close_find(cx);
            return;
        }
        let Some(name) = self.poster(cx) else { return };
        let mut find = Find::new(None, None, None);
        find.by = Some(name);
        self.find = Some(find);
        self.sync(None, cx);
    }

    /// The header's **Poster's comments** button, on a story's thread.
    pub(super) fn poster_pill(&self, p: &Palette, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let name = self.poster(cx)?;
        let tip = format!("List every comment by {name}, who posted this story");
        Some(
            pill("thread-poster", "Poster's comments", AppIcon::User, false, p)
                .tooltip(move |window, cx| gpui_kit::component::tooltip::Tooltip::new(tip.clone()).build(window, cx))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_poster(cx))),
        )
    }
}

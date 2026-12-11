//! The "You were here" pill over a thread's replies (see
//! `state::were_here`): it shows while comments are new since your last
//! visit and the last one you could have read is loaded; clicking it shows
//! the top-level reply holding that comment and picks it.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context};
use hn_api::ItemId;

use super::super::thread::ThreadView;
use crate::state::{AppState, were_here};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

impl ThreadView {
    /// Work out where you were, note it for the cards, and say where it is.
    fn were_here(&self, cx: &mut Context<Self>) -> Option<ItemId> {
        let since = self.last_visit().filter(|_| self.new_count(cx) > 0);
        let here = since.and_then(|since| {
            let store = AppState::items(cx).read(cx);
            were_here::pick(store, store.get(self.id)?, since)
        });
        were_here::set(self.id, here, cx);
        here
    }

    /// The pill, when there is somewhere to go back to.
    pub(super) fn here_pill(&self, p: &Palette, cx: &mut Context<Self>) -> Option<AnyElement> {
        let here = self.were_here(cx)?;
        let kids = self.kids(cx);
        let store = AppState::items(cx).read(cx);
        // The top-level reply the comment sits under.
        let mut top = here;
        while let Some(parent) = store.get(top).and_then(|i| i.parent).filter(|p| *p != self.id) {
            top = parent;
        }
        let ix = kids.iter().position(|k| *k == top)?;
        let tip = "The newest comment from before your last visit. Click to go to its conversation";
        let pill = pill("thread-were-here", "You were here", AppIcon::Pin, false, p)
            .tooltip(move |window, cx| Tooltip::new(tip).build(window, cx))
            .on_click(cx.listener(move |this, _, _, cx| this.jump_to_reply(ix, top, cx)));
        Some(pill.into_any_element())
    }
}

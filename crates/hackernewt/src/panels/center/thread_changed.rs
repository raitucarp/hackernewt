//! "Since your last visit": under the replies line, when comments are new
//! since you last read the thread, where they landed, by conversation
//! (see `state::what_changed`): "3 under @brannoch, 2 new top-level
//! replies".

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};

use super::ThreadView;
use crate::state::{AppState, account, what_changed};
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};

impl ThreadView {
    pub(super) fn changed_line(&self, p: &Palette, cx: &mut Context<Self>) -> Option<AnyElement> {
        let fresh = self.new_count(cx) as usize;
        let since = self.last_visit().filter(|_| fresh > 0 && self.find.is_none())?;
        let changed = {
            let store = AppState::items(cx).read(cx);
            what_changed::of(store, store.get(self.id)?, since)
        };
        if changed.total() == 0 {
            return None;
        }
        let me = account::user(cx);
        let mut said = format!("Since your last visit: {}", what_changed::line(&changed, me.as_deref()));
        if changed.total() < fresh {
            said.push_str(&format!(" · {} more still loading", fresh - changed.total()));
        }
        let row = div()
            .id("thread-what-changed")
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(16.))
            .pb(px(8.))
            .text_xs()
            .text_color(p.muted)
            .child(glyph(AppIcon::Sparkles, 12., p.ember))
            .child(said);
        Some(row.into_any_element())
    }
}

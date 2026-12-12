//! "Since your last visit": under the replies line, when comments are new
//! since you last read the thread, where they landed, by conversation
//! (see `state::what_changed`): "3 under @brannoch, 2 new top-level
//! replies". Each named part is a link: clicking it shows that reply
//! card and picks it, as the outline does.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, div, px};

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
        let kids = self.kids(cx);
        let parts = what_changed::parts(&changed, me.as_deref());
        let last = parts.len().saturating_sub(1);
        let parts = parts.into_iter().enumerate().map(|(n, (text, at))| {
            let comma = if n == last { "" } else { "," };
            let Some(at) = at else { return div().child(format!("{text}{comma}")).into_any_element() };
            let ix = kids.iter().position(|k| *k == at).unwrap_or(0);
            let link = div()
                .id(SharedString::from(format!("what-changed-{n}")))
                .text_color(p.ember)
                .cursor_pointer()
                .hover(|el| el.underline())
                .on_click(cx.listener(move |this, _, _, cx| this.jump_to_reply(ix, at, cx)))
                .child(text);
            div().flex().child(link).child(comma).into_any_element()
        });
        let loading = (changed.total() < fresh).then(|| format!("· {} more still loading", fresh - changed.total()));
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
            .flex_wrap()
            .child("Since your last visit:")
            .children(parts)
            .children(loading);
        Some(row.into_any_element())
    }
}

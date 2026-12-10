//! Newest first: a thread can list its direct replies by when they were
//! posted, latest at the top, instead of in Hacker News's ranking. Ids
//! grow with time, so nothing has to load to sort them. The conversation
//! under each reply keeps its order. The choice is remembered.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, Stateful, Window};
use hn_api::ItemId;

use super::thread::ThreadView;
use crate::state::prefs;
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

/// `kids` as Hacker News ranks them, or newest first.
pub fn ordered(kids: &[ItemId], newest: bool) -> Vec<ItemId> {
    let mut kids = kids.to_vec();
    if newest {
        kids.sort_unstable_by(|a, b| b.cmp(a));
    }
    kids
}

impl ThreadView {
    /// This thread's direct replies, in the chosen order.
    pub(super) fn kids(&self, cx: &Context<Self>) -> Vec<ItemId> {
        self.item(self.id, cx).map(|item| ordered(&item.kids, prefs::get(cx).newest_first)).unwrap_or_default()
    }

    /// Sort the replies newest first, or back to Hacker News's order.
    pub fn toggle_order(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        use gpui_kit::component::WindowExt as _;
        let newest = !prefs::get(cx).newest_first;
        prefs::update(cx, |p| p.newest_first = newest);
        window.push_notification(if newest { "Newest replies first" } else { "Replies in Hacker News order" }, cx);
    }

    /// The header's switch.
    pub(super) fn order_pill(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let newest = prefs::get(cx).newest_first;
        let tip = if newest {
            "Replies newest first. Click for Hacker News's order"
        } else {
            "Show the newest replies first"
        };
        pill("thread-order", "Newest first", AppIcon::Clock, newest, p)
            .tooltip(move |window, cx| Tooltip::new(tip).build(window, cx))
            .on_click(cx.listener(|this, _, window, cx| this.toggle_order(window, cx)))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn newest_first_reverses_by_id() {
        assert_eq!(super::ordered(&[5, 9, 7], true), vec![9, 7, 5]);
        assert_eq!(super::ordered(&[5, 9, 7], false), vec![5, 9, 7]);
    }
}

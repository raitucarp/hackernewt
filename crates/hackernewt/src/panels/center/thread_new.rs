//! New since your last visit. Reopening a story you read before marks the
//! comments posted since with **New**; the line over the replies counts
//! them, and **Show new** (or n) lists them all, each with the replies
//! leading to it, in the find list (see `thread_find`). n and p step
//! through them. The visit is the one in the reading history from before
//! this thread opened, as opening it marks it read again.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, Stateful};

use super::thread::ThreadView;
use super::thread_find::Find;
use crate::state::prefs;
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

impl ThreadView {
    /// When you last read this story, if you have (Unix seconds).
    pub(super) fn last_visit(&self) -> Option<i64> {
        self.visit.map(|v| v.at)
    }

    /// Comments posted since your last visit, by the comment count then
    /// and now; nothing has to load to count them.
    pub(super) fn new_count(&self, cx: &Context<Self>) -> u32 {
        let (Some(visit), Some(item)) = (self.visit, self.item(self.id, cx)) else { return 0 };
        visit.new_since(u32::try_from(item.descendants.max(0)).unwrap_or(u32::MAX))
    }

    /// Whether the new comments are listed.
    pub(super) fn showing_new(&self) -> bool {
        self.find.as_ref().is_some_and(|f| f.since.is_some())
    }

    /// "Hide read": fold the comments posted before your last visit, in
    /// every thread, until it is turned off.
    pub(super) fn read_pill(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let on = prefs::get(cx).fold_read;
        let tip = if on {
            "Comments from before your last visit are folded. Click to show them all"
        } else {
            "Fold the comments you read on your last visit"
        };
        pill("thread-hide-read", "Hide read", AppIcon::Check, on, p)
            .tooltip(move |window, cx| Tooltip::new(tip).build(window, cx))
            .on_click(cx.listener(move |_, _, _, cx| prefs::update(cx, |prefs| prefs.fold_read = !on)))
    }

    /// n / p: list the new comments, or step to the next (or previous) one.
    pub fn step_new(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.showing_new() {
            self.step_find(delta, cx);
            return;
        }
        let Some(since) = self.last_visit().filter(|_| self.new_count(cx) > 0) else { return };
        self.find = Some(Find::new_since(since));
        self.sync(None, cx);
    }
}

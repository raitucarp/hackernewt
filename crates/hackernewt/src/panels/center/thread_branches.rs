//! A thread's branches by size. The outline over the replies draws each
//! top-level reply as a bar as wide as the discussion under it; clicking
//! one jumps to it. Best of the thread lists the comments that drew the
//! most replies, each with the replies leading to it (in the find list,
//! see `thread_find`), loading the whole tree as it goes.

use std::collections::HashMap;

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, div, px};
use hn_api::{Item, ItemId};

use super::thread::ThreadView;
use super::thread_find::Find;
use crate::state::{AppState, ItemStore};
use crate::theme::{Palette, gradient};
use crate::util::format;

/// Comments Best of the thread lists at most.
const BEST: usize = 12;
/// Direct replies a comment needs to count.
const MIN: usize = 2;
/// Top-level replies the outline needs to be worth drawing.
const OUTLINE: usize = 3;

/// `id` and the comments under it that are loaded, counting each reply
/// not loaded yet as one.
pub fn size(store: &ItemStore, id: ItemId) -> usize {
    let (mut n, mut stack) = (0, vec![id]);
    while let Some(id) = stack.pop() {
        n += 1;
        if let Some(item) = store.get(id) {
            stack.extend(item.kids.iter().copied());
        }
    }
    n
}

/// Best of the thread: of `found` (every comment, in reading order), the
/// ones with the most direct replies, then the most under them in all.
pub fn rank(found: &[&Item]) -> Vec<ItemId> {
    let mut under: HashMap<ItemId, usize> = HashMap::new();
    // Replies come after their parents in reading order, so backwards each
    // comment's replies are counted before it.
    for item in found.iter().rev() {
        let n = item.kids.iter().map(|k| under.get(k).map_or(1, |u| u + 1)).sum();
        under.insert(item.id, n);
    }
    let mut ranked: Vec<(usize, usize, ItemId)> = found.iter().filter(|i| i.is_visible() && i.kids.len() >= MIN).map(|i| (i.kids.len(), under[&i.id], i.id)).collect();
    ranked.sort_by_key(|&(direct, all, id)| (std::cmp::Reverse((direct, all)), id));
    ranked.into_iter().take(BEST).map(|(_, _, id)| id).collect()
}

impl ThreadView {
    /// Whether Best of the thread is listed.
    pub(super) fn showing_best(&self) -> bool {
        self.find.as_ref().is_some_and(|f| f.best)
    }

    /// List Best of the thread, or go back to the thread.
    pub fn toggle_best(&mut self, cx: &mut Context<Self>) {
        if self.showing_best() {
            self.close_find(cx);
            return;
        }
        let mut find = Find::new(None, None, None);
        find.best = true;
        self.find = Some(find);
        self.sync(None, cx);
    }

    /// Show top-level reply `ix` (`id`) and pick it, as j/k would.
    pub(super) fn jump_to_reply(&mut self, ix: usize, id: ItemId, cx: &mut Context<Self>) {
        self.shown = self.shown.max(ix + 1);
        self.sync(None, cx);
        (self.selected, self.picked, self.reveal) = (None, Some(id), true);
        cx.notify();
    }

    /// The outline of the top-level replies, when there are a few.
    pub(super) fn outline(&self, p: &Palette, cx: &mut Context<Self>) -> Option<AnyElement> {
        let kids = self.kids(cx);
        let store = AppState::items(cx).read(cx);
        let sizes: Vec<(ItemId, usize, String)> = kids.iter().map(|&id| (id, size(store, id), store.get(id).map(|i| i.author().to_string()).unwrap_or_default())).collect();
        let most = sizes.iter().map(|s| s.1).max().filter(|_| sizes.len() >= OUTLINE)?;
        let bars = sizes.into_iter().enumerate().map(|(ix, (id, n, by))| {
            let tip = match (by.is_empty(), n - 1) {
                (true, _) => format!("Reply {} · loading", ix + 1),
                (false, 0) => format!("{by} · no replies yet"),
                (false, r) => format!("{by} · {} {}", format::compact(r as i64), format::noun(r, "reply", "replies")),
            };
            let picked = self.picked == Some(id);
            div()
                .id(SharedString::from(format!("outline-{id}")))
                .h_full()
                .min_w(px(3.))
                .rounded(px(3.))
                .cursor_pointer()
                .bg(gradient::with_alpha(p.ember, if picked { 1.0 } else { 0.18 + 0.62 * n as f32 / most as f32 }))
                .hover(|el| el.bg(p.ember))
                .tooltip(move |window, cx| Tooltip::new(format!("{tip}. Click to jump to it.")).build(window, cx))
                .on_click(cx.listener(move |this, _, _, cx| this.jump_to_reply(ix, id, cx)))
                .map(|mut el| {
                    el.style().flex_grow = Some(n as f32);
                    el.style().flex_basis = Some(px(0.).into());
                    el
                })
        });
        Some(div().id("thread-outline").flex().h(px(8.)).gap(px(2.)).mx(px(16.)).mb(px(6.)).children(bars).into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn comment(id: ItemId, kids: &[ItemId]) -> Item {
        Item { id, by: Some("ana".into()), text: Some("hi".into()), kids: kids.to_vec(), ..Item::default() }
    }

    #[test]
    fn most_direct_replies_first_then_most_in_all() {
        // 1 has replies 2 and 3; 2 has 4 and 5; 6 has 7 and 8, and 7 has 9.
        let items =
            [comment(1, &[2, 3]), comment(2, &[4, 5]), comment(4, &[]), comment(5, &[]), comment(3, &[]), comment(6, &[7, 8]), comment(7, &[9]), comment(9, &[]), comment(8, &[])];
        let found: Vec<&Item> = items.iter().collect();
        assert_eq!(rank(&found), vec![1, 6, 2]);
    }
}

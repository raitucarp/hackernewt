//! The thread's map: a thin strip beside the replies with one segment per
//! direct reply, in reading order, as tall as the conversation under it.
//! A segment holding comments new since your last visit is orange; the
//! picked reply's is outlined. Signed in, a dot marks the conversations
//! you wrote in. Hover one for who started it, how big it is, and your
//! part in it; click it to go there.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, div, px, relative};
use hn_api::ItemId;

use super::super::thread::ThreadView;
use super::super::thread_tree::walk;
use crate::state::{AppState, account};
use crate::theme::{Palette, gradient};
use crate::util::format::noun;

/// Fewer direct replies than this need no map.
const FEWEST: usize = 4;

/// One direct reply: who wrote it, comments in it, how many are new,
/// how many are yours and how many answer yours.
struct Branch {
    id: ItemId,
    by: String,
    size: usize,
    new: usize,
    mine: usize,
    to_you: usize,
}

impl ThreadView {
    fn branches(&self, cx: &Context<Self>) -> Vec<Branch> {
        let store = AppState::items(cx).read(cx);
        let since = self.visit.map(|v| v.at);
        let me = account::user(cx);
        let by_me = |id: Option<ItemId>| me.as_deref().is_some_and(|me| id.and_then(|id| store.get(id)).is_some_and(|c| c.author() == me));
        self.kids(cx)
            .into_iter()
            .filter_map(|id| {
                let reply = store.get(id).filter(|r| !r.deleted && !r.dead)?;
                let under = walk(store, reply).0;
                let all = || std::iter::once(reply).chain(under.iter().copied());
                let new = since.map_or(0, |at| all().filter(|c| c.time > at).count());
                let mine = all().filter(|c| by_me(Some(c.id))).count();
                let to_you = all().filter(|c| !by_me(Some(c.id)) && by_me(c.parent)).count();
                Some(Branch { id, by: reply.author().to_string(), size: under.len() + 1, new, mine, to_you })
            })
            .collect()
    }

    /// The strip, for a thread with a few replies or more.
    pub(super) fn map(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let branches = self.branches(cx);
        if branches.len() < FEWEST {
            return None;
        }
        let p = *Palette::get(cx);
        let total = branches.iter().map(|b| b.size).sum::<usize>().max(1) as f32;
        let segments = branches.into_iter().enumerate().map(|(ix, b)| {
            let picked = self.picked == Some(b.id);
            let color = if b.new > 0 { p.ember } else { gradient::with_alpha(p.lagoon, 0.55) };
            let mut tip = format!("@{} · {} {}", b.by, b.size, noun(b.size, "comment", "comments"));
            if b.new > 0 {
                tip.push_str(&format!(" · {} new", b.new));
            }
            if b.mine > 0 {
                tip.push_str(&format!(" · {} yours", b.mine));
            }
            if b.to_you > 0 {
                tip.push_str(&format!(" · {} {} you", b.to_you, noun(b.to_you, "reply to", "replies to")));
            }
            let dot = (b.mine > 0).then(|| div().absolute().top(px(1.5)).left(px(-1.)).size(px(9.)).rounded_full().bg(p.text).border_2().border_color(p.surface));
            let tip = SharedString::from(tip);
            let id = b.id;
            div()
                .id(SharedString::from(format!("thread-map-{id}")))
                .w_full()
                .h(relative(b.size as f32 / total))
                .min_h(px(4.))
                .py(px(1.5))
                .cursor_pointer()
                .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                .on_click(cx.listener(move |this, _, _, cx| this.go_to_reply(ix, id, cx)))
                .relative()
                .child(div().size_full().rounded(px(2.)).bg(color).when(picked, |el| el.border_1().border_color(p.text)).hover(|el| el.bg(p.ember)))
                .children(dot)
        });
        Some(div().id("thread-map").flex_none().w(px(7.)).h_full().py(px(10.)).ml(px(4.)).mr(px(2.)).flex().flex_col().children(segments).into_any_element())
    }

    /// Show direct reply `ix` (`id`), revealing more replies if it's past them.
    fn go_to_reply(&mut self, ix: usize, id: ItemId, cx: &mut Context<Self>) {
        if ix >= self.shown {
            self.shown = ix + 1;
            self.sync(None, cx);
        }
        (self.selected, self.picked, self.reveal) = (None, Some(id), true);
        cx.notify();
    }
}

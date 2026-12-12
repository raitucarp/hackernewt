//! The line over a thread's replies: how many there are and the buttons
//! for the thread (new, You were here (see `thread_here`), poster's comments, best, order, collapse, every reply, Latest
//! (see `thread_latest`), Quiet for… (see `thread_quiet`), At a glance (see `ui::thread_glance`) and find),
//! or while a list is showing, what it holds. Under it, the outline of
//! the top-level branches (see `thread_outline`), where the new comments
//! landed (see `thread_changed`) and the words folded in this thread (see
//! `thread_fold`).

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};

use super::thread::ThreadView;

#[path = "thread_changed.rs"]
mod changed;
#[path = "thread_fold.rs"]
mod fold;
#[path = "thread_here.rs"]
mod here;
#[path = "thread_latest.rs"]
mod latest;
#[path = "thread_quiet.rs"]
mod quiet;
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;

impl ThreadView {
    /// The line over the replies: their count and the Find button, or
    /// while finding, how many matched.
    pub(super) fn header_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = *Palette::get(cx);
        let story = self.item(self.id, cx);
        let total = story.as_ref().map(|i| i.kids.len()).unwrap_or_default();
        let long = story.as_ref().and_then(crate::state::reading_time::thread).map(|m| format!(" · {}", crate::state::reading_time::thread_label(m))).unwrap_or_default();
        let fresh = self.new_count(cx);
        let label = match self.find.as_ref().filter(|f| f.active()) {
            Some(f) if f.span.is_some() && f.loading > 0 => format!("{} in {} so far · loading {} more comments…", f.matches.len(), f.span.unwrap_or_default(), f.loading),
            Some(f) if f.span.is_some() => format!("{} {} in {}", f.matches.len(), crate::util::format::noun(f.matches.len(), "comment", "comments"), f.span.unwrap_or_default()),
            Some(f) if f.since.is_some() && f.loading > 0 => format!("{} new so far · loading {} more comments…", f.matches.len(), f.loading),
            Some(f) if f.since.is_some() => format!("{} new since your last visit", f.matches.len()),
            Some(f) if f.by.is_some() && f.loading > 0 => format!("{} by the poster so far · loading {} more comments…", f.matches.len(), f.loading),
            Some(f) if f.best && f.loading > 0 => format!("Best of the thread so far · loading {} more comments…", f.loading),
            Some(f) if f.best && f.matches.len() == 1 => "Best of the thread: the comment that drew the most replies".to_string(),
            Some(f) if f.best => format!("Best of the thread: the {} comments that drew the most replies", f.matches.len()),
            Some(f) if f.by.is_some() => format!("{} {} by the poster", f.matches.len(), crate::util::format::noun(f.matches.len(), "comment", "comments")),
            Some(f) if f.loading > 0 => format!("{} matches so far · loading {} more comments…", f.matches.len(), f.loading),
            Some(f) if f.matches.len() == 1 => format!("1 match in {} comments", f.searched),
            Some(f) => format!("{} matches in {} comments", f.matches.len(), f.searched),
            None if fresh > 0 => format!("{total} replies · {fresh} new since your last visit{long}"),
            None => format!("{total} replies{long}"),
        };
        let story_id = self.id;
        let glance = pill("thread-glance", "At a glance", AppIcon::Chart, false, &p).on_click(move |_, window, cx| crate::ui::thread_glance::open(story_id, window, cx));
        let find = pill("thread-find", "Find in thread", AppIcon::Search, false, &p).on_click(cx.listener(|this, _, window, cx| this.open_find(window, cx)));
        let best = pill("thread-best", "Best of thread", AppIcon::Medal, false, &p).on_click(cx.listener(|this, _, _, cx| this.toggle_best(cx)));
        let show_new = pill("thread-new", "Show new", AppIcon::Sparkles, true, &p).on_click(cx.listener(|this, _, _, cx| this.step_new(1, cx)));
        let line = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .px(px(16.))
            .py(px(10.))
            .text_sm()
            .text_color(p.muted)
            .child(glyph(
                if self.showing_best() {
                    AppIcon::Medal
                } else if self.showing_poster() {
                    AppIcon::User
                } else if self.showing_new() {
                    AppIcon::Sparkles
                } else if self.find.is_some() {
                    AppIcon::Search
                } else {
                    AppIcon::Comment
                },
                14.,
                p.ember,
            ))
            .child(div().flex_1().min_w(px(180.)).child(label))
            .when(self.find.is_none() && fresh > 0, |el| el.child(show_new))
            .when(self.find.is_none(), |el| el.children(self.here_pill(&p, cx)))
            .when(self.find.is_none() && self.visit.is_some() && total > 0, |el| el.child(self.read_pill(&p, cx)))
            .when(self.find.is_none() && total > 0, |el| {
                el.children(self.poster_pill(&p, cx))
                    .child(best)
                    .child(self.order_pill(&p, cx))
                    .child(self.collapse_pill(&p, cx))
                    .children(self.every_pill(&p, cx))
                    .child(self.latest_button(cx))
                    .child(self.quiet_button(&p, cx))
                    .child(glance)
                    .child(find)
            });
        let outline = self.find.is_none().then(|| self.outline(&p, cx)).flatten();
        let (changed, folded) = (self.changed_line(&p, cx), self.fold_strip(&p, cx));
        div().flex().flex_col().child(line).children(changed).children(folded).children(outline).into_any_element()
    }
}

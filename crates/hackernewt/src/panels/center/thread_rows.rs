//! Drawing a thread's rows: parents, the post, its growth, reading mode's
//! article, the reply box, and the replies or what find turned up; beside
//! them, the thread's map (see `thread_map`); over them, Catch up's bar.

#[path = "thread_catch_up.rs"]
mod catch_up;
#[path = "thread_map.rs"]
mod map;

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Render, Window, div, list, px};

use super::thread::{Row, ThreadView};
use crate::state::AppState;
use crate::ui::post::{Density, PostCard};
use crate::ui::scrollbar;
use crate::ui::skeleton::PostSkeleton;

impl ThreadView {
    fn render_row(&mut self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let selected = self.selected == Some(ix);
        let Some(&(row, _)) = self.rows.get(ix) else { return div().into_any_element() };
        // The author of the row above, when it is a parent.
        let parent = match ix.checked_sub(1).and_then(|i| self.rows.get(i)).map(|r| r.0) {
            Some(Row::Ancestor(id)) => self.item(id, cx).map(|i| i.author().to_string()),
            _ => None,
        };
        let op = AppState::items(cx).read(cx).poster(self.id);
        let is_op = |item: &hn_api::Item| item.parent.is_some() && op.is_some() && item.by == op;
        match row {
            Row::Ancestor(id) => match self.item(id, cx) {
                Some(a) => {
                    let mine = is_op(&a);
                    PostCard::new("ancestor", a).density(Density::Compact).reply_to(parent).selected(selected).op(mine).into_any_element()
                }
                None => PostSkeleton::new(2).into_any_element(),
            },
            Row::Focus => match self.item(self.id, cx) {
                Some(item) => {
                    let mine = is_op(&item);
                    let card = PostCard::new("focus", item).density(Density::Focus).reply_to(parent).framed().selected(selected).op(mine);
                    div().p(px(12.)).child(card).into_any_element()
                }
                None => PostSkeleton::new(3).into_any_element(),
            },
            Row::Discussed => self.discussed_row(cx),
            Row::Poll => self.poll_row(cx),
            Row::Related => self.related_row(cx),
            Row::Trend => self.item(self.id, cx).and_then(|item| crate::ui::trend::panel(&item, cx)).unwrap_or_else(|| div().into_any_element()),
            Row::Composer => self.composer.clone().into_any_element(),
            Row::Header => self.header_row(cx),
            Row::Replies => self.replies_row(cx),
            Row::More => self.more_row(cx),
            Row::Match(id) => self.match_row(id, cx),
            Row::Article => self.article_row(cx),
            Row::Next => self.next_row(cx),
        }
    }
}

impl Render for ThreadView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if crate::state::find_word::waiting(self.id, cx) {
            cx.defer_in(window, |this, window, cx| this.find_wanted(window, cx));
        }
        if crate::state::latest::waiting(self.id, cx) {
            cx.defer_in(window, |this, _, cx| this.latest_wanted(cx));
        }
        if self.rows.is_empty() && crate::ui::offline_note::offline(cx) {
            return crate::ui::offline_note::note("this thread", crate::theme::Palette::get(cx)).into_any_element();
        }
        if self.rows.is_empty() && AppState::items(cx).read(cx).failed(self.id) {
            return super::thread_failed::note(self.id, crate::theme::Palette::get(cx));
        }
        if self.rows.is_empty() {
            return div().size_full().children((0..3).map(|_| PostSkeleton::new(3))).into_any_element();
        }
        self.scroll_to_match();
        self.note_place(cx);
        self.scroll_to_reply(cx);
        let view = cx.entity().downgrade();
        let rows = list(self.list.clone(), move |ix, _, cx| {
            let row = view.update(cx, |this, cx| this.render_row(ix, cx)).unwrap_or_else(|_| div().into_any_element());
            div().w_full().child(row).into_any_element()
        })
        .size_full();
        let probe = self.width.probe(cx.weak_entity(), |this, _| this.list.remeasure_items(0..this.rows.len()));
        let pinned = self.pinned(cx);
        let resume = self.resume_pill(cx);
        let body = div().flex_1().min_h_0().relative().child(probe).child(rows).child(scrollbar::overlay("thread-scrollbar", &self.list)).children(pinned).children(resume);
        let body = div().flex_1().min_h_0().flex().child(body.h_full().min_w_0()).children(self.map(cx));
        let bar = self.find_bar(cx);
        // Reading width: the thread keeps a column of its own in the middle.
        let column = div().size_full().flex().flex_col().when_some(crate::state::prefs::get(cx).reading_width.max(), |el, w| el.max_w(px(w)));
        let column = column.children(self.catch_up_bar(cx)).children(bar).child(body);
        div().size_full().flex().justify_center().capture_key_down(cx.listener(Self::find_key)).child(column).into_any_element()
    }
}

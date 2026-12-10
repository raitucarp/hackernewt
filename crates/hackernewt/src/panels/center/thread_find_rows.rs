//! What find in a thread draws: the bar above the thread, the line over the
//! replies (their count, or how the search went), and one card per match
//! with the replies leading to it. New comments (see `thread_new`) use the
//! same bar and cards, with no search box.

use gpui_kit::component::input::Input;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, SharedString, Stateful, div, px};
use hn_api::ItemId;

use super::thread::ThreadView;
use super::thread_tree::path;
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::marked::marked;
use crate::ui::pill::pill;
use crate::ui::reach::Reach as _;
use crate::util::{html, time};

/// A small square button in the find bar.
fn button(id: &'static str, label: &'static str, tip: &'static str, p: &Palette) -> Stateful<Div> {
    div()
        .id(id)
        .size(px(28.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(8.))
        .cursor_pointer()
        .reach(tip, p)
        .text_sm()
        .text_color(p.muted)
        .hover(|el| el.bg(p.surface_hover).text_color(p.text))
        .tooltip(move |window, cx| gpui_kit::component::tooltip::Tooltip::new(tip).build(window, cx))
        .child(label)
}

impl ThreadView {
    pub(super) fn find_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let find = self.find.as_ref()?;
        let p = *Palette::get(cx);
        let status = match (find.active(), find.matches.len()) {
            (false, _) => String::new(),
            (true, 0) if find.loading > 0 => if find.input.is_none() { "Loading…" } else { "Searching…" }.to_string(),
            (true, 0) if find.by.is_some() => "None yet".to_string(),
            (true, 0) => if find.since.is_some() { "None loaded" } else { "No matches" }.to_string(),
            (true, n) => format!("{} of {n}", find.current + 1),
        };
        let fresh = find.since.is_some();
        let what = match (&find.input, find.since, &find.by) {
            (Some(input), _, _) => div().flex_1().child(Input::new(input).appearance(false).cleanable(true)),
            (None, _, Some(by)) => div().flex_1().text_sm().text_color(p.text).child(format!("Comments by {by}, who posted the story")),
            (None, since, None) => div().flex_1().text_sm().text_color(p.text).child(format!("New since your last visit {}", time::ago_phrase(since.unwrap_or_default()))),
        };
        let tips = if find.by.is_some() {
            ["Previous comment by the poster", "Next comment by the poster"]
        } else if fresh {
            ["Previous new comment (P)", "Next new comment (N)"]
        } else {
            ["Previous match (Shift+Enter)", "Next match (Enter)"]
        };
        let bar = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(6.))
            .px(px(12.))
            .py(px(8.))
            .border_b_1()
            .border_color(p.hairline)
            .bg(p.surface)
            .child(glyph(
                if find.by.is_some() {
                    AppIcon::User
                } else if fresh {
                    AppIcon::Sparkles
                } else {
                    AppIcon::Search
                },
                15.,
                p.ember,
            ))
            .child(what)
            .child(div().min_w(px(84.)).text_sm().text_color(p.muted).child(status))
            .child(button("find-prev", "↑", tips[0], &p).on_click(cx.listener(|this, _, _, cx| this.step_find(-1, cx))))
            .child(button("find-next", "↓", tips[1], &p).on_click(cx.listener(|this, _, _, cx| this.step_find(1, cx))))
            .child(button("find-close", "×", "Close (Esc)", &p).on_click(cx.listener(|this, _, _, cx| this.close_find(cx))));
        Some(bar.into_any_element())
    }

    /// The line over the replies: their count and the Find button, or
    /// while finding, how many matched.
    pub(super) fn header_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = *Palette::get(cx);
        let total = self.item(self.id, cx).map(|i| i.kids.len()).unwrap_or_default();
        let fresh = self.new_count(cx);
        let label = match self.find.as_ref().filter(|f| f.active()) {
            Some(f) if f.since.is_some() && f.loading > 0 => format!("{} new so far · loading {} more comments…", f.matches.len(), f.loading),
            Some(f) if f.since.is_some() => format!("{} new since your last visit", f.matches.len()),
            Some(f) if f.by.is_some() && f.loading > 0 => format!("{} by the poster so far · loading {} more comments…", f.matches.len(), f.loading),
            Some(f) if f.by.is_some() => format!("{} {} by the poster", f.matches.len(), crate::util::format::noun(f.matches.len(), "comment", "comments")),
            Some(f) if f.loading > 0 => format!("{} matches so far · loading {} more comments…", f.matches.len(), f.loading),
            Some(f) if f.matches.len() == 1 => format!("1 match in {} comments", f.searched),
            Some(f) => format!("{} matches in {} comments", f.matches.len(), f.searched),
            None if fresh > 0 => format!("{total} replies · {fresh} new since your last visit"),
            None => format!("{total} replies"),
        };
        let find = pill("thread-find", "Find in thread", AppIcon::Search, false, &p).on_click(cx.listener(|this, _, window, cx| this.open_find(window, cx)));
        let show_new = pill("thread-new", "Show new", AppIcon::Sparkles, true, &p).on_click(cx.listener(|this, _, _, cx| this.step_new(1, cx)));
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(16.))
            .py(px(10.))
            .text_sm()
            .text_color(p.muted)
            .child(glyph(
                if self.showing_poster() {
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
            .child(div().flex_1().child(label))
            .when(self.find.is_none() && fresh > 0, |el| el.child(show_new))
            .when(self.find.is_none() && total > 0, |el| el.children(self.poster_pill(&p, cx)).child(self.order_pill(&p, cx)).child(self.collapse_pill(&p, cx)).child(find))
            .into_any_element()
    }

    /// One match: the replies above it, one line each, then the match with
    /// what was searched for marked. Clicking opens it in its own thread.
    pub(super) fn match_row(&self, id: ItemId, cx: &mut Context<Self>) -> AnyElement {
        let p = *Palette::get(cx);
        let Some(find) = &self.find else { return div().into_any_element() };
        let current = find.matches.get(find.current) == Some(&id);
        let store = AppState::items(cx).read(cx);
        let Some(item) = store.get(id).cloned() else { return div().into_any_element() };
        let above = path(store, self.id, id);
        let needle: Vec<String> = [find.query.clone()].into_iter().filter(|q| !q.is_empty()).collect();
        let lines = above.iter().enumerate().map(|(depth, reply)| {
            let excerpt = html::excerpt(reply.text.as_deref().unwrap_or_default(), 140);
            div()
                .flex()
                .gap(px(6.))
                .pl(px(depth.min(8) as f32 * 10.))
                .text_xs()
                .text_color(p.subtle)
                .child(crate::ui::user_name::UserName::new(format!("find-up-{}", reply.id), reply.author().to_string()).weight(gpui_kit::FontWeight::SEMIBOLD).color(p.muted))
                .child(div().min_w_0().truncate().child(excerpt))
        });
        let body = html::plain(item.text.as_deref().unwrap_or_default());
        let card = div()
            .id(SharedString::from(format!("find-match-{id}")))
            .flex()
            .flex_col()
            .gap(px(6.))
            .p(px(14.))
            .rounded(px(14.))
            .border_1()
            .border_color(if current { p.ember } else { p.border })
            .bg(gradient::panel(&p, 160.))
            .cursor_pointer()
            .reach("Open this comment", &p)
            .hover(|el| el.border_color(gradient::with_alpha(p.ember, 0.6)))
            .on_click(move |_, _, cx| AppState::go(Route::Item(id), cx))
            .when(!above.is_empty(), |el| el.child(div().flex().flex_col().gap(px(3.)).pb(px(4.)).border_b_1().border_color(p.hairline).children(lines)))
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .text_xs()
                    .text_color(p.subtle)
                    .child(crate::ui::user_name::UserName::new(format!("find-{id}"), item.author().to_string()).weight(gpui_kit::FontWeight::SEMIBOLD).color(p.text))
                    .child(crate::ui::ago::ago(SharedString::from(format!("find-time-{id}")), item.time))
                    .child(div().flex_1())
                    .child(format!("#{id}")),
            )
            .child(div().text_sm().text_color(p.text).child(marked(&body, &needle, &p)));
        let last = find.matches.last() == Some(&id);
        // Room under the last match, so any match can scroll to the top.
        let end_label = if find.by.is_some() {
            "End of the poster's comments"
        } else if find.since.is_some() {
            "End of new comments"
        } else {
            "End of matches"
        };
        let end = div().pt(px(14.)).pb(px(480.)).flex().justify_center().text_xs().text_color(p.subtle).child(end_label);
        div().px(px(12.)).py(px(5.)).child(card).when(last, |el| el.child(end)).into_any_element()
    }
}

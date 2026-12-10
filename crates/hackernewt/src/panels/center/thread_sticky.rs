//! The bar pinned over a thread once its post has scrolled away: the story
//! (title, author, points, replies, site) and, when a comment is focused,
//! whose comment it is, so the context stays in sight among the replies.
//! Clicking it goes back to the top.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, ListOffset, SharedString, div, px};

use super::thread::{Row, ThreadView};
use crate::theme::{Palette, gradient};
use crate::ui::avatar::UserAvatar;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;
use crate::util::{format, time};

/// Scrolled this far into the focused post, it counts as gone.
const PIN_INSIDE: f32 = 140.;

impl ThreadView {
    /// The pinned bar, when the focused post is out of sight.
    pub(super) fn pinned(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let focus = self.rows.iter().position(|(row, _)| *row == Row::Focus)?;
        let top = self.list.logical_scroll_top();
        if top.item_ix < focus || (top.item_ix == focus && f32::from(top.offset_in_item) < PIN_INSIDE) {
            return None;
        }
        let root_id = match self.rows.first() {
            Some((Row::Ancestor(id), _)) => *id,
            _ => self.id,
        };
        let root = self.item(root_id, cx)?;
        let focused = (root_id != self.id).then(|| self.item(self.id, cx)).flatten();
        let p = *Palette::get(cx);
        let title = root.title.clone().unwrap_or_else(|| format!("Comment by {}", root.author()));
        let author: SharedString = root.author().to_string().into();
        let mut facts = vec![];
        if root.title.is_some() {
            facts.push(format!("{} points", format::compact(root.score)));
            facts.push(format!("{} comments", format::compact(root.descendants)));
        }
        facts.extend(root.domain());
        facts.push(time::ago(root.time));
        let list = self.list.clone();
        let bar = div()
            .id("thread-pinned")
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(16.))
            .py(px(8.))
            .bg(gradient::with_alpha(p.surface, 0.96))
            .border_b_1()
            .border_color(p.hairline)
            .shadow(gradient::elevation(&p))
            .cursor_pointer()
            .reach("Back to the top of the thread", &p)
            .on_click(move |_, _, _| list.scroll_to(ListOffset { item_ix: 0, offset_in_item: px(0.) }))
            .child(UserAvatar::new("pinned", author.clone()).size(30.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(div().text_sm().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).truncate().child(title))
                    .child(
                        div()
                            .flex()
                            .gap(px(4.))
                            .min_w_0()
                            .text_xs()
                            .text_color(p.muted)
                            .child("by")
                            .child(crate::ui::user_name::UserName::new("pinned", author.clone()).color(p.muted))
                            .child(div().min_w_0().truncate().child(format!("· {}", facts.join(" · ")))),
                    )
                    .when_some(focused, |el, f| {
                        el.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(5.))
                                .text_xs()
                                .text_color(p.ember)
                                .child(glyph(AppIcon::Thread, 11., p.ember))
                                .child("Reading")
                                .child(crate::ui::user_name::UserName::new("pinned-reading", f.author().to_string()).label(format!("@{}'s", f.author())).color(p.ember))
                                .child("comment"),
                        )
                    }),
            )
            .child(div().flex_none().flex().items_center().gap(px(4.)).text_xs().text_color(p.subtle).child("Top").child(glyph(AppIcon::Upvote, 12., p.subtle)));
        Some(bar.into_any_element())
    }
}

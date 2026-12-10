//! Resume where you stopped: a thread notes how far into its replies you
//! read (see `state::resume`), and opening it again shows a pill at the
//! top that goes back there. Scrolling away from the top dismisses it.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, ListOffset, div, px};

use super::thread::{Row, ThreadView};
use crate::state::resume;
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

impl ThreadView {
    /// Note where the reader is; called after each layout.
    pub(super) fn note_place(&mut self, cx: &mut Context<Self>) {
        let Some(replies) = self.rows.iter().position(|(row, _)| *row == Row::Replies) else { return };
        let top = self.list.logical_scroll_top();
        let at_top = top.item_ix == 0 && f32::from(top.offset_in_item) < 60.;
        if self.offer.is_some() {
            if at_top {
                return;
            }
            self.offer = None;
        }
        let offset = match top.item_ix {
            ix if ix < replies => 0.,
            ix if ix == replies => f32::from(top.offset_in_item),
            // Past the replies (More, the next story): keep the last place.
            _ => return,
        };
        resume::note(self.id, offset, self.shown, cx);
    }

    /// Go back to where the reader stopped last time.
    fn resume(&mut self, cx: &mut Context<Self>) {
        let Some(spot) = self.offer.take() else { return };
        self.shown = self.shown.max(spot.shown);
        self.sync(None, cx);
        if let Some(replies) = self.rows.iter().position(|(row, _)| *row == Row::Replies) {
            self.list.scroll_to(ListOffset { item_ix: replies, offset_in_item: px(spot.offset) });
        }
        cx.notify();
    }

    /// The pill over the top of the thread while a place is on offer.
    pub(super) fn resume_pill(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let spot = self.offer?;
        let p = *Palette::get(cx);
        let label = format!("Resume where you stopped · {}", crate::util::time::ago_phrase(spot.at));
        let go = div()
            .id("thread-resume")
            .flex()
            .items_center()
            .gap(px(6.))
            .pl(px(12.))
            .pr(px(6.))
            .h(px(30.))
            .rounded_full()
            .bg(gradient::accent(&p, 90.))
            .shadow(gradient::elevation(&p))
            .text_xs()
            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
            .text_color(p.on_accent)
            .cursor_pointer()
            .reach("Resume where you stopped", &p)
            .hover(|el| el.opacity(0.9))
            .on_click(cx.listener(|this, _, _, cx| this.resume(cx)))
            .child(glyph(AppIcon::Resume, 13., p.on_accent))
            .child(label)
            .child(
                div()
                    .id("thread-resume-close")
                    .size(px(20.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .hover(|el| el.bg(gradient::with_alpha(p.on_accent, 0.18)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        cx.stop_propagation();
                        this.offer = None;
                        cx.notify();
                    }))
                    .child(glyph(AppIcon::Close, 11., p.on_accent)),
            );
        Some(div().absolute().top(px(12.)).left_0().right_0().flex().justify_center().child(go).into_any_element())
    }
}

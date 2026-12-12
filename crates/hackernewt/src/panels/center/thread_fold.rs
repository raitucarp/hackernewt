//! "Folded in this thread": over the replies, the words folded in just
//! this thread (see `state::fold_here`), each with × to stop folding it.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, div, px};

use super::ThreadView;
use crate::state::fold_here;
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

impl ThreadView {
    pub(super) fn fold_strip(&self, p: &Palette, cx: &mut Context<Self>) -> Option<AnyElement> {
        let story = self.id;
        let words = fold_here::words(story, cx);
        if words.is_empty() {
            return None;
        }
        let chip = |word: String| {
            let gone = word.clone();
            div()
                .id(SharedString::from(format!("fold-here-{word}")))
                .flex()
                .items_center()
                .gap(px(4.))
                .pl(px(8.))
                .pr(px(6.))
                .h(px(22.))
                .rounded_full()
                .bg(p.surface_hover)
                .border_1()
                .border_color(p.border)
                .text_xs()
                .text_color(p.text)
                .cursor_pointer()
                .reach(format!("Stop folding “{word}” here"), p)
                .hover(|el| el.border_color(p.ember))
                .on_click(move |_, _, cx: &mut App| fold_here::remove(story, &gone, cx))
                .child(word)
                .child(glyph(AppIcon::Close, 10., p.muted))
        };
        let strip = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.))
            .px(px(16.))
            .pb(px(8.))
            .text_xs()
            .text_color(p.subtle)
            .child(glyph(AppIcon::Funnel, 12., p.subtle))
            .child("Folded in this thread:")
            .children(words.into_iter().map(chip));
        Some(strip.into_any_element())
    }
}

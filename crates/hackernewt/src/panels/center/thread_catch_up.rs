//! The bar over a thread opened by Catch up (see `state::catch_up`): where
//! you are in the run, the next story's title, and buttons for the next
//! thread (Done on the last) and for stopping.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, div, px};

use super::super::thread::ThreadView;
use crate::state::{AppState, catch_up};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;

impl ThreadView {
    pub(super) fn catch_up_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let id = self.id;
        let (at, of) = catch_up::place(id, cx)?;
        let p = *Palette::get(cx);
        let next = catch_up::after(id, cx).map(|next| title(next, cx));
        let said = match &next {
            Some(title) => format!("Catching up · {at} of {of} · next: {title}"),
            None => format!("Catching up · {at} of {of} · the last one"),
        };
        let go = match next {
            Some(_) => pill("catch-up-next", "Next thread", AppIcon::ChevronRight, true, &p),
            None => pill("catch-up-done", "Done", AppIcon::Check, true, &p),
        }
        .on_click(move |_, _, cx| catch_up::next(id, cx));
        let stop = pill("catch-up-stop", "Stop", AppIcon::Close, false, &p).on_click(|_, _, cx| catch_up::stop(cx));
        let bar = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .mx(px(12.))
            .mt(px(8.))
            .px(px(12.))
            .py(px(6.))
            .rounded(px(10.))
            .bg(gradient::accent_soft(&p, 90., 0.14))
            .border_1()
            .border_color(gradient::with_alpha(p.ember, 0.35))
            .child(glyph(AppIcon::EyeOn, 14., p.ember))
            .child(div().flex_1().min_w_0().truncate().text_sm().text_color(p.text).child(said))
            .child(stop)
            .child(go);
        Some(bar.into_any_element())
    }
}

/// A story's title; the bar cuts it short where it runs out of room.
fn title(id: hn_api::ItemId, cx: &App) -> SharedString {
    AppState::items(cx).read(cx).get(id).map_or_else(|| "Loading…".into(), |item| item.title().to_string().into())
}

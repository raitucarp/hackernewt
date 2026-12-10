//! "Offline · showing saved and cached" beside the update notice while
//! Hacker News does not answer. It goes away by itself once it answers
//! again; a click asks right away instead of waiting for the next check.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{App, MouseButton, div, px};

use super::on_press;
use crate::state::AppState;
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

const TIP: &str = "Hacker News isn't answering, so you're reading what's saved and cached. Click to check again now.";

/// Nothing while online.
pub fn badge(p: &Palette, cx: &App) -> Option<impl IntoElement> {
    if AppState::live(cx).read(cx).online {
        return None;
    }
    Some(
        div()
            .id("offline-badge")
            .occlude()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(6.))
            .h(px(30.))
            .px(px(12.))
            .mr(px(4.))
            .rounded_full()
            .border_1()
            .border_color(p.border)
            .bg(p.surface)
            .text_xs()
            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
            .text_color(p.muted)
            .cursor_pointer()
            .hover(|el| el.bg(p.surface_hover))
            .tooltip(|window, cx| Tooltip::new(TIP).build(window, cx))
            .reach(TIP, p)
            .on_key_press(|cx| AppState::hub(cx).check_online())
            .on_mouse_down(MouseButton::Left, on_press(|cx| AppState::hub(cx).check_online()))
            .child(glyph(AppIcon::Offline, 14., p.rose))
            .child(div().text_color(p.text).child("Offline"))
            .child("·")
            .child("showing saved and cached"),
    )
}

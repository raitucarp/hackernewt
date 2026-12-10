//! "Update to 0.1.4" beside the settings button when a newer release is
//! out: the label opens the release page, the cross skips that version.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{App, MouseButton, div, px};

use super::on_press;
use crate::state::update;
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;
use crate::util::browser;

/// Nothing unless a newer release is on offer.
pub fn button(p: &Palette, cx: &App) -> Option<impl IntoElement> {
    let release = update::offer(cx)?;
    let page = release.page().to_string();
    let open = div()
        .id("update-open")
        .occlude()
        .flex()
        .items_center()
        .gap(px(6.))
        .h_full()
        .pl(px(12.))
        .pr(px(4.))
        .cursor_pointer()
        .tooltip(|window, cx| Tooltip::new("Open the release page to download it").build(window, cx))
        .reach(format!("Update to {}", release.version()), p)
        .on_key_press({
            let page = page.clone();
            move |cx| browser::open(&page, cx)
        })
        .on_mouse_down(MouseButton::Left, on_press(move |cx| browser::open(&page, cx)))
        .child(glyph(AppIcon::Download, 13., p.on_accent))
        .child(format!("Update to {}", release.version()));
    let hover = p.on_accent.opacity(0.18);
    let skip = div()
        .id("update-skip")
        .occlude()
        .size(px(22.))
        .mr(px(4.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover(move |el| el.bg(hover))
        .tooltip(|window, cx| Tooltip::new("Skip this version").build(window, cx))
        .reach("Skip this version", p)
        .on_key_press(update::skip)
        .on_mouse_down(MouseButton::Left, on_press(update::skip))
        .child(glyph(AppIcon::WinClose, 11., p.on_accent));
    Some(
        div()
            .flex()
            .flex_none()
            .items_center()
            .h(px(30.))
            .mr(px(4.))
            .rounded_full()
            .bg(gradient::accent(p, 90.))
            .text_xs()
            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
            .text_color(p.on_accent)
            .child(open)
            .child(skip),
    )
}

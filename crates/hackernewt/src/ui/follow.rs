//! The Follow button: "Follow" in a soft accent until you follow someone,
//! then a quiet "Following" with a check. Clicking toggles it and says so
//! in a toast. Used on profiles, their pinned bar and profile cards.

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, SharedString, Stateful, div, px};

use crate::state::follows;
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

/// `small` fits a card's name row; otherwise it matches the profile's
/// other buttons.
pub fn button(id: impl Into<SharedString>, name: &str, small: bool, p: &Palette, cx: &App) -> Stateful<Div> {
    let followed = follows::follows(name, cx);
    let (label, icon) = if followed { ("Following", AppIcon::UserCheck) } else { ("Follow", AppIcon::UserPlus) };
    let ink = if followed { p.muted } else { p.ember };
    let tip: SharedString = if followed {
        format!("Stop following {name}").into()
    } else {
        format!("See {name}'s posts on the Following page").into()
    };
    let name = name.to_string();
    div()
        .id(id.into())
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .px(px(if small { 10. } else { 14. }))
        .h(px(if small { 26. } else { 32. }))
        .rounded_full()
        .text_color(ink)
        .map(|el| if small { el.text_xs() } else { el.text_sm() })
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .cursor_pointer()
        .reach(tip.clone(), p)
        .map(|el| {
            if followed {
                el.border_1().border_color(p.border).bg(p.surface).hover(|el| el.bg(p.surface_hover))
            } else {
                el.bg(gradient::with_alpha(p.ember, if p.dark { 0.14 } else { 0.1 })).hover(|el| el.bg(gradient::with_alpha(p.ember, if p.dark { 0.22 } else { 0.16 })))
            }
        })
        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            let said = follows::toggle(&name, cx);
            window.push_notification(said, cx);
        })
        .child(glyph(icon, if small { 12. } else { 14. }, ink))
        .child(label)
}

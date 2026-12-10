//! The round icon buttons at the right of the title bar: the command
//! palette, Settings and the theme, each with its shortcut in a tooltip.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{MouseButton, div, px};

use super::on_press;
use crate::state::AppState;
use crate::theme::{self, Palette};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

pub(super) fn palette_button(p: &Palette) -> impl IntoElement {
    let tip = if cfg!(target_os = "macos") { "Command palette (⌘P)" } else { "Command palette (Ctrl+P)" };
    div()
        .id("palette-button")
        .occlude()
        .size(px(34.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover(|el| el.bg(p.surface_hover))
        .reach("Command palette", p)
        .on_click(|event, window, cx| {
            if event.is_keyboard() {
                window.dispatch_action(Box::new(crate::keys::OpenPalette), cx);
            }
        })
        .tooltip(move |window, cx| Tooltip::new(tip).build(window, cx))
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
            window.dispatch_action(Box::new(crate::keys::OpenPalette), cx);
        })
        .child(glyph(AppIcon::Command, 17., p.muted))
}

/// Focus mode: only the center column. Lit while it's on.
pub(super) fn focus_button(p: &Palette, cx: &gpui_kit::App) -> impl IntoElement {
    let on = crate::state::focus_mode::on(cx);
    let tip = if on { "Leave focus mode (F11)" } else { "Focus mode: hide the side panels (F11)" };
    div()
        .id("focus-button")
        .occlude()
        .size(px(34.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .when(on, |el| el.bg(p.ember.opacity(0.16)))
        .hover(|el| el.bg(p.surface_hover))
        .reach(tip, p)
        .on_click(|event, window, cx| {
            if event.is_keyboard() {
                window.dispatch_action(Box::new(crate::keys::ToggleFocus), cx);
            }
        })
        .tooltip(move |window, cx| Tooltip::new(tip).build(window, cx))
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
            window.dispatch_action(Box::new(crate::keys::ToggleFocus), cx);
        })
        .child(glyph(AppIcon::Focus, 17., if on { p.ember } else { p.muted }))
}

pub(super) fn settings_button(p: &Palette) -> impl IntoElement {
    div()
        .id("settings-button")
        .occlude()
        .size(px(34.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover(|el| el.bg(p.surface_hover))
        .tooltip(|window, cx| Tooltip::new(if cfg!(target_os = "macos") { "Settings (⌘,)" } else { "Settings (Ctrl+,)" }).build(window, cx))
        .reach("Settings", p)
        .on_key_press(|cx| AppState::go(crate::state::Route::Settings, cx))
        .on_mouse_down(MouseButton::Left, on_press(|cx| AppState::go(crate::state::Route::Settings, cx)))
        .child(glyph(AppIcon::Settings, 17., p.muted))
}

pub(super) fn theme_toggle(p: &Palette) -> impl IntoElement {
    let icon = if p.dark { AppIcon::Sun } else { AppIcon::Moon };
    let keys = if cfg!(target_os = "macos") { "⌘⇧L" } else { "Ctrl+Shift+L" };
    let tip = if p.dark { format!("Light theme ({keys})") } else { format!("Dark theme ({keys})") };
    div()
        .id("theme-toggle")
        .occlude()
        .size(px(34.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover(|el| el.bg(p.surface_hover))
        .reach(tip.clone(), p)
        .on_key_press(theme::toggle)
        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
        .on_mouse_down(MouseButton::Left, on_press(theme::toggle))
        .child(glyph(icon, 17., p.muted))
}

//! Bespoke minimize / maximize / close buttons. On Windows each button is a
//! native hit-test region (snap layouts keep working); elsewhere they act
//! on click.

use gpui_kit::prelude::*;
use gpui_kit::{App, Hsla, SharedString, Window, WindowControlArea, div, px};

use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};

#[derive(IntoElement)]
pub struct WindowControls {
    maximized: bool,
}

impl WindowControls {
    pub fn new(maximized: bool) -> Self {
        Self { maximized }
    }
}

#[derive(Clone, Copy)]
enum Control {
    Minimize,
    Maximize,
    Close,
}

fn button(control: Control, icon: AppIcon, hover: Hsla, hover_fg: Hsla, p: &Palette) -> impl IntoElement {
    let (id, area) = match control {
        Control::Minimize => ("win-min", WindowControlArea::Min),
        Control::Maximize => ("win-max", WindowControlArea::Max),
        Control::Close => ("win-close", WindowControlArea::Close),
    };
    let group: SharedString = format!("{id}-g").into();
    let windows = cfg!(target_os = "windows");
    div()
        .id(id)
        .group(group.clone())
        .occlude()
        .w(px(46.))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .when(windows, |el| el.window_control_area(area))
        .when(!windows, |el| {
            el.on_click(move |_, window, _| match control {
                Control::Minimize => window.minimize_window(),
                Control::Maximize => window.zoom_window(),
                Control::Close => window.remove_window(),
            })
        })
        .child(
            div()
                .size(px(30.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(9.))
                .group_hover(group.clone(), |el| el.bg(hover))
                .child(glyph(icon, 15., p.muted).group_hover(group, |el| el.text_color(hover_fg))),
        )
}

impl RenderOnce for WindowControls {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        if cfg!(target_os = "macos") {
            return div().into_any_element();
        }
        let p = *Palette::get(cx);
        let max_icon = if self.maximized { AppIcon::WinRestore } else { AppIcon::WinMaximize };
        div()
            .flex()
            .h_full()
            .child(button(Control::Minimize, AppIcon::WinMinimize, p.surface_hover, p.text, &p))
            .child(button(Control::Maximize, max_icon, p.surface_hover, p.text, &p))
            .child(button(Control::Close, AppIcon::WinClose, gradient::with_alpha(p.rose, 0.9), p.on_accent, &p))
            .into_any_element()
    }
}

//! Focus mode: only the center column, for reading without the side
//! panels. F11 (or `z` while reading) and the title bar's button turn it
//! on and off; it lasts until you leave it or quit.

use gpui_kit::{App, Global};

#[derive(Default)]
struct Focus(bool);

impl Global for Focus {}

pub fn on(cx: &App) -> bool {
    cx.try_global::<Focus>().is_some_and(|f| f.0)
}

pub fn toggle(cx: &mut App) {
    use gpui_kit::component::WindowExt as _;
    let now = !on(cx);
    cx.set_global(Focus(now));
    let said = if now { "Focus mode · F11 or z to leave" } else { "Focus mode off" };
    if let Some(window) = cx.active_window() {
        let _ = window.update(cx, |_, window, cx| window.push_notification(said, cx));
    }
    cx.refresh_windows();
}

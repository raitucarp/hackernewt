//! The main window: client-side decorations so the app draws its own title
//! bar and window controls. Size, position and maximized state are saved
//! as they change and restored on the next launch.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::component::TitleBar;
use gpui_kit::{App, AppContext as _, Bounds, Context, Subscription, Task, Window, WindowBounds, WindowOptions, open_window, point, px, size};
use serde::{Deserialize, Serialize};

use crate::state::AppState;
use crate::workspace::Workspace;

const RESTORE_SIZE: (f32, f32) = (1440., 900.);
const MIN_SIZE: (f32, f32) = (1080., 640.);
const BOUNDS_KEY: &str = "window_bounds";
/// Resizing fires many events; save once things settle.
const SAVE_AFTER: Duration = Duration::from_millis(600);

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
enum Mode {
    Windowed,
    Maximized,
    Fullscreen,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Saved {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    mode: Mode,
}

impl Saved {
    fn from_bounds(bounds: WindowBounds) -> Self {
        let (mode, b) = match bounds {
            WindowBounds::Windowed(b) => (Mode::Windowed, b),
            WindowBounds::Maximized(b) => (Mode::Maximized, b),
            WindowBounds::Fullscreen(b) => (Mode::Fullscreen, b),
        };
        let f = f32::from;
        Self { x: f(b.origin.x), y: f(b.origin.y), w: f(b.size.width), h: f(b.size.height), mode }
    }

    fn to_bounds(self) -> WindowBounds {
        let b = Bounds::new(point(px(self.x), px(self.y)), size(px(self.w.max(MIN_SIZE.0)), px(self.h.max(MIN_SIZE.1))));
        match self.mode {
            Mode::Windowed => WindowBounds::Windowed(b),
            Mode::Maximized => WindowBounds::Maximized(b),
            Mode::Fullscreen => WindowBounds::Fullscreen(b),
        }
    }
}

/// The saved placement, if it still lands on a connected display.
fn restored(cx: &App) -> Option<WindowBounds> {
    let saved: Saved = AppState::hub(cx).store().setting(BOUNDS_KEY)?;
    let bounds = saved.to_bounds();
    let inner = bounds.get_bounds();
    cx.displays().iter().any(|d| d.bounds().intersects(&inner)).then_some(bounds)
}

/// Save the window's placement whenever it moves or resizes (debounced).
pub fn remember_bounds<T: 'static>(window: &mut Window, cx: &mut Context<T>) -> Subscription {
    let pending: Rc<Cell<Option<Task<()>>>> = Rc::default();
    cx.observe_window_bounds(window, move |_, window, cx| {
        let saved = Saved::from_bounds(window.window_bounds());
        // Minimized windows report a placeholder far off-screen.
        if saved.w < MIN_SIZE.0 / 2. || saved.h < MIN_SIZE.1 / 2. {
            return;
        }
        let store = AppState::hub(cx).store().clone();
        let executor = cx.background_executor().clone();
        pending.set(Some(cx.background_spawn(async move {
            executor.timer(SAVE_AFTER).await;
            if let Err(err) = store.set_setting(BOUNDS_KEY, &saved) {
                log::warn!("could not save the window placement: {err}");
            }
        })));
    })
}

/// The app's identity with the operating system: the Windows AppUserModelID,
/// the Linux desktop file and the macOS bundle identifier.
pub const APP_ID: &str = "dev.hackernewt.HackerNewt";

pub fn open_main(cx: &mut App) {
    let restore = Bounds::centered(None, size(px(RESTORE_SIZE.0), px(RESTORE_SIZE.1)), cx);
    // Demo mode: always the same size, never the saved placement.
    let demo = crate::demo::get(cx).map(|demo| demo.size.map(|(w, h)| WindowBounds::Windowed(Bounds::new(point(px(40.), px(40.)), size(px(w), px(h))))));
    let bounds = match demo {
        Some(sized) => sized.unwrap_or(WindowBounds::Maximized(restore)),
        None => restored(cx).unwrap_or(WindowBounds::Maximized(restore)),
    };
    let options =
        WindowOptions { window_bounds: Some(bounds), window_min_size: Some(size(px(MIN_SIZE.0), px(MIN_SIZE.1))), app_id: Some(APP_ID.into()), ..TitleBar::window_options() };
    let opened = open_window(options, cx, |window, cx| {
        window.set_window_title("HackerNewt");
        cx.new(|cx| Workspace::new(window, cx))
    });
    if let Err(err) = opened {
        log::error!("cannot open the main window: {err}");
        cx.quit();
        return;
    }
    // Once, however many times the window is opened again from the tray.
    static WATCHING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !WATCHING.swap(true, std::sync::atomic::Ordering::Relaxed) {
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() && !crate::desktop::keeps_running(cx) {
                cx.quit();
            }
        })
        .detach();
    }
    cx.activate(true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placement_round_trips() {
        let saved = Saved { x: 40., y: 30., w: 1300., h: 820., mode: Mode::Maximized };
        assert_eq!(Saved::from_bounds(saved.to_bounds()), saved);
        let tiny = Saved { w: 10., h: 10., ..saved }.to_bounds().get_bounds();
        assert_eq!(f32::from(tiny.size.width), MIN_SIZE.0);
    }
}

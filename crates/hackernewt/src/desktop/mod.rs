//! HackerNewt beyond its window: an icon in the tray (the menu bar on
//! macOS) with what's new, staying alive when the window closes, and a
//! hotkey that brings the window forward from any app with search focused.

mod hotkey;
mod prefs;
#[cfg(any(windows, target_os = "macos"))]
mod tray;
#[cfg(target_os = "linux")]
#[path = "tray_linux.rs"]
mod tray;

pub use hotkey::{CHOICES, failure as hotkey_failure};
pub use prefs::{get, update};

use gpui_kit::App;

use crate::state::Route;

/// What the tray and the hotkey ask for, from the platform's own thread.
/// Only the tray sends `Go` and `Quit`; BSDs have no tray.
#[cfg_attr(not(any(windows, target_os = "macos", target_os = "linux")), allow(dead_code))]
enum Signal {
    Show,
    Go(Route),
    Quit,
}

/// Whether this platform has a tray icon.
pub const HAS_TRAY: bool = cfg!(any(windows, target_os = "macos", target_os = "linux"));

pub fn init(cx: &mut App) {
    prefs::init(cx);
    // Demo runs (the docs' screenshots) leave the desktop alone.
    if crate::demo::get(cx).is_some() {
        return;
    }
    let (tx, rx) = flume::unbounded();
    hotkey::init(tx.clone(), cx);
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    tray::init(tx, cx);
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    drop(tx);
    cx.spawn(async move |cx| {
        while let Ok(signal) = rx.recv_async().await {
            cx.update(|cx| match signal {
                Signal::Show => bring_forward(cx),
                Signal::Go(route) => {
                    bring_forward(cx);
                    crate::state::AppState::go(route, cx);
                }
                Signal::Quit => cx.quit(),
            });
        }
    })
    .detach();
}

/// Whether closing the window leaves HackerNewt running in the tray.
pub fn keeps_running(cx: &App) -> bool {
    let desktop = get(cx);
    HAS_TRAY && crate::demo::get(cx).is_none() && desktop.tray && desktop.keep_running && tray_up(cx)
}

/// Whether the icon is there to open the window again: on Linux only if a
/// tray host took it.
#[cfg(target_os = "linux")]
fn tray_up(cx: &App) -> bool {
    tray::shown(cx)
}

#[cfg(not(target_os = "linux"))]
fn tray_up(_: &App) -> bool {
    true
}

/// Bring the window forward, opening it again if it was closed, with the
/// search box focused.
pub fn bring_forward(cx: &mut App) {
    if cx.windows().is_empty() {
        crate::window::open_main(cx);
    }
    cx.activate(true);
    for window in cx.windows() {
        let _ = window.update(cx, |_, window, _| window.activate_window());
    }
    crate::panels::titlebar::focus_search(cx);
}

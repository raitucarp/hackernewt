//! HackerNewt beyond its window: an icon in the tray (the menu bar on
//! macOS) with what's new, staying alive when the window closes, and a
//! hotkey that brings the window forward from any app with search focused.

mod hotkey;
pub mod instance;
mod prefs;
#[cfg(any(windows, target_os = "macos"))]
mod tray;
#[cfg(target_os = "linux")]
#[path = "tray_linux.rs"]
mod tray;
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
mod tray_words;

pub use hotkey::{CHOICES, failure as hotkey_failure};
pub use prefs::{get, update};

use gpui_kit::{App, actions};

use crate::state::Route;

/// What the tray and the hotkey ask for, from the platform's own thread.
/// Only the tray sends `Go`, `CatchUp` and `Quit`; BSDs have no tray.
#[cfg_attr(not(any(windows, target_os = "macos", target_os = "linux")), allow(dead_code))]
enum Signal {
    Show,
    Go(Route),
    /// Read the watched threads with new comments, one after another.
    CatchUp,
    Quit,
}

/// Whether this platform has a tray icon.
pub const HAS_TRAY: bool = cfg!(any(windows, target_os = "macos", target_os = "linux"));

actions!(dock, [DockInbox, DockFollowing, DockDigest]);

/// The jump list (Windows) and Dock menu (macOS): Inbox, Following and the
/// Daily digest. Release builds only on Windows, where the list belongs to
/// the app's ID and a debug build would point the installed app's at itself.
fn dock_menu(tx: &flume::Sender<Signal>, cx: &mut App) {
    for (n, (_, route)) in instance::DOCK.iter().enumerate() {
        let (tx, route) = (tx.clone(), *route);
        let send = move |cx: &mut App| drop((tx.send(Signal::Go(route())), cx));
        match n {
            0 => cx.on_action(move |_: &DockInbox, cx| send(cx)),
            1 => cx.on_action(move |_: &DockFollowing, cx| send(cx)),
            _ => cx.on_action(move |_: &DockDigest, cx| send(cx)),
        };
    }
    if cfg!(target_os = "macos") || (cfg!(windows) && !cfg!(debug_assertions)) {
        let [inbox, following, digest] = instance::DOCK.map(|(name, _)| name);
        cx.set_dock_menu(vec![gpui_kit::MenuItem::action(inbox, DockInbox), gpui_kit::MenuItem::action(following, DockFollowing), gpui_kit::MenuItem::action(digest, DockDigest)]);
    }
}

pub fn init(instance: std::path::PathBuf, cx: &mut App) {
    prefs::init(cx);
    // Demo runs (the docs' screenshots) leave the desktop alone.
    if crate::demo::get(cx).is_some() {
        return;
    }
    let (tx, rx) = flume::unbounded();
    instance::listen(instance, tx.clone());
    dock_menu(&tx, cx);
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
                Signal::CatchUp => {
                    bring_forward(cx);
                    crate::state::catch_up::start(cx);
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

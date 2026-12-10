//! The global hotkey: from any app, it brings HackerNewt forward with the
//! search box focused.

use std::str::FromStr as _;

use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use gpui_kit::{App, BorrowAppContext as _, Global};

use super::Signal;

/// The hotkeys offered: how Settings shows each, and how it is registered.
pub const CHOICES: [(&str, &str); 4] = if cfg!(target_os = "macos") {
    [("⌃⌥N", "ctrl+alt+KeyN"), ("⌃⌥Space", "ctrl+alt+Space"), ("⌃⇧Space", "ctrl+shift+Space"), ("⌃⌥H", "ctrl+alt+KeyH")]
} else {
    [("Ctrl+Alt+N", "ctrl+alt+KeyN"), ("Ctrl+Alt+Space", "ctrl+alt+Space"), ("Ctrl+Shift+Space", "ctrl+shift+Space"), ("Ctrl+Alt+H", "ctrl+alt+KeyH")]
};

struct Keys {
    manager: Option<GlobalHotKeyManager>,
    current: Option<HotKey>,
    failed: Option<&'static str>,
}

impl Global for Keys {}

pub(super) fn init(tx: flume::Sender<Signal>, cx: &mut App) {
    let manager = GlobalHotKeyManager::new().map_err(|err| log::warn!("no global hotkeys here: {err}")).ok();
    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        if event.state == HotKeyState::Pressed {
            let _ = tx.send(Signal::Show);
        }
    }));
    cx.set_global(Keys { manager, current: None, failed: None });
    apply(cx);
    cx.observe_global::<super::prefs::Desktop>(apply).detach();
}

/// Register the chosen hotkey, letting go of the one before.
fn apply(cx: &mut App) {
    let wanted = super::get(cx).hotkey.and_then(|spec| HotKey::from_str(&spec).ok());
    cx.update_global::<Keys, _>(|keys, _| {
        if keys.current == wanted && keys.failed.is_none() {
            return;
        }
        let Some(manager) = &keys.manager else {
            keys.failed = Some("Global hotkeys aren't available on this desktop.");
            return;
        };
        if let Some(old) = keys.current.take() {
            let _ = manager.unregister(old);
        }
        keys.failed = None;
        if let Some(new) = wanted {
            match manager.register(new) {
                Ok(()) => keys.current = Some(new),
                Err(err) => {
                    log::warn!("could not register the global hotkey: {err}");
                    keys.failed = Some("Another app already uses this hotkey: pick another.");
                }
            }
        }
    });
}

/// Why the chosen hotkey isn't working, if it isn't.
pub fn failure(cx: &App) -> Option<&'static str> {
    cx.try_global::<Keys>().and_then(|keys| keys.failed)
}

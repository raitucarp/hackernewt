//! The desktop settings (tray, keep running, global hotkey), saved on
//! their own under `desktop`.

use gpui_kit::{App, AppContext as _, Global};
use serde::{Deserialize, Serialize};

use crate::state::AppState;

const KEY: &str = "desktop";

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Desktop {
    /// The tray icon, on Windows and macOS.
    pub tray: bool,
    /// Closing the window leaves HackerNewt running in the tray.
    pub keep_running: bool,
    /// The global hotkey as `global-hotkey` reads it ("ctrl+alt+KeyN"), or none.
    pub hotkey: Option<String>,
}

impl Default for Desktop {
    fn default() -> Self {
        Self { tray: true, keep_running: false, hotkey: Some(super::CHOICES[0].1.to_string()) }
    }
}

impl Global for Desktop {}

pub(super) fn init(cx: &mut App) {
    let desktop: Desktop = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(desktop);
}

pub fn get(cx: &App) -> Desktop {
    cx.try_global::<Desktop>().cloned().unwrap_or_default()
}

pub fn update(cx: &mut App, change: impl FnOnce(&mut Desktop)) {
    let mut desktop = get(cx);
    change(&mut desktop);
    cx.set_global(desktop.clone());
    cx.refresh_windows();
    let store = AppState::hub(cx).store().clone();
    cx.background_spawn(async move {
        if let Err(err) = store.set_setting(KEY, &desktop) {
            log::warn!("could not save the desktop settings: {err}");
        }
    })
    .detach();
}

//! Which settings tab is open. Kept app-wide so Settings reopens where it
//! was left, and so other places can link straight to a tab ("Sign in to
//! vote" opens Account).

use gpui_kit::{App, Global};

use super::{AppState, Route};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    Appearance,
    Account,
    Avatars,
    Filters,
    Data,
    Browser,
    Shortcuts,
    About,
}

impl SettingsTab {
    pub const ALL: [SettingsTab; 8] = [Self::Appearance, Self::Account, Self::Avatars, Self::Filters, Self::Data, Self::Browser, Self::Shortcuts, Self::About];
}

#[derive(Default)]
struct OpenTab(SettingsTab);

impl Global for OpenTab {}

pub fn current(cx: &App) -> SettingsTab {
    cx.try_global::<OpenTab>().map(|t| t.0).unwrap_or_default()
}

pub fn select(tab: SettingsTab, cx: &mut App) {
    cx.set_global(OpenTab(tab));
    cx.refresh_windows();
}

/// Show Settings at `tab`.
pub fn open(tab: SettingsTab, cx: &mut App) {
    select(tab, cx);
    AppState::go(Route::Settings, cx);
}

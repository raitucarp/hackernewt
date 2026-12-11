//! Theming, IDE style: named themes (built-in and user JSON files), a dark
//! and a light slot for the quick toggle, and user typography. Everything is
//! layered on GPUI Kit's theme so kit components follow along, and every
//! choice is persisted in the cache. Light and dark can also switch by
//! themselves (see `auto`), and an accent colour of your own can stand in
//! for any theme's (see `accent`).

pub mod accent;
pub mod auto;
mod brand;
pub mod gradient;
mod palette;
pub mod registry;
pub mod spec;
pub mod typography;
mod watch;

pub use palette::Palette;

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::{App, Global, SharedString};

use crate::state::AppState;
use registry::ThemeRegistry;
use typography::Typography;

const THEME_KEY: &str = "theme";
const DARK_SLOT: &str = "theme_dark";
const LIGHT_SLOT: &str = "theme_light";
/// Written by earlier versions: "dark" or "light".
const LEGACY_MODE_KEY: &str = "theme_mode";

/// The name of the theme on screen.
pub struct ActiveTheme(pub SharedString);

impl Global for ActiveTheme {}

/// The kit's own monospace family, restored when the user clears theirs.
struct KitMono(SharedString);

impl Global for KitMono {}

fn setting(key: &str, cx: &App) -> Option<String> {
    AppState::hub(cx).store().setting(key)
}

fn save(key: &str, value: &str, cx: &App) {
    let _ = AppState::hub(cx).store().set_setting(key, &value.to_string());
}

/// Load themes and typography, then apply the saved theme.
pub fn init(cx: &mut App) {
    let folder = AppState::hub(cx).paths().themes();
    let _ = std::fs::create_dir_all(&folder);
    cx.set_global(ThemeRegistry::load(folder));
    cx.set_global(KitMono(Theme::global(cx).mono_font_family.clone()));
    cx.set_global(Typography::restore(cx));
    let saved = setting(THEME_KEY, cx);
    let legacy_light = setting(LEGACY_MODE_KEY, cx).as_deref() == Some("light");
    let name = ThemeRegistry::global(cx).resolve(saved.as_deref(), !legacy_light).name.clone();
    apply(&name, cx);
    watch::start(cx);
    auto::start(cx);
}

pub fn is_dark(cx: &App) -> bool {
    Palette::get(cx).dark
}

pub fn current(cx: &App) -> SharedString {
    cx.global::<ActiveTheme>().0.clone()
}

/// Switch to `name`, remembering it for its appearance's slot.
pub fn select(name: &str, cx: &mut App) {
    let Some(entry) = ThemeRegistry::global(cx).get(name).cloned() else { return };
    save(THEME_KEY, &entry.name, cx);
    save(if entry.palette.dark { DARK_SLOT } else { LIGHT_SLOT }, &entry.name, cx);
    apply(&entry.name, cx);
}

/// Flip between the last used dark theme and the last used light theme.
pub fn toggle(cx: &mut App) {
    let want_dark = !is_dark(cx);
    let slot = setting(if want_dark { DARK_SLOT } else { LIGHT_SLOT }, cx);
    let name = ThemeRegistry::global(cx).resolve(slot.as_deref(), want_dark).name.clone();
    log::debug!("theme toggle -> {name}");
    select(&name, cx);
}

/// Re-read the user's themes folder and re-apply the current theme.
pub fn reload(cx: &mut App) {
    let folder = ThemeRegistry::global(cx).folder.clone();
    cx.set_global(ThemeRegistry::load(folder));
    let name = current(cx);
    let resolved = ThemeRegistry::global(cx).resolve(Some(&name), is_dark(cx)).name.clone();
    apply(&resolved, cx);
}

/// Save the current colours as an editable theme file and load it.
pub fn export_current(cx: &mut App) -> Option<std::path::PathBuf> {
    let name = format!("{} Custom", current(cx));
    let palette = *Palette::get(cx);
    let path = ThemeRegistry::global(cx).export(&name, &palette).ok()?;
    reload(cx);
    select(&name, cx);
    Some(path)
}

/// Use swatch `name` as the accent over every theme, or None for each
/// theme's own.
pub fn set_accent(name: Option<&str>, cx: &mut App) {
    accent::choose(name, cx);
    let name = current(cx);
    apply(&name, cx);
}

pub fn set_typography(typography: Typography, cx: &mut App) {
    typography.save(cx);
    cx.set_global(typography);
    let name = current(cx);
    apply(&name, cx);
}

fn apply(name: &str, cx: &mut App) {
    let entry = ThemeRegistry::global(cx).resolve(Some(name), true).clone();
    let palette = accent::over(entry.palette, accent::chosen(cx).as_deref());
    let typography = Typography::get(cx).clone();
    let kit_mono = cx.global::<KitMono>().0.clone();
    let mode = if palette.dark { ThemeMode::Dark } else { ThemeMode::Light };
    Theme::change(mode, None, cx);
    Theme::update(cx, |theme| {
        theme.mono_font_family = kit_mono;
        brand::apply(theme, &palette, &typography);
    });
    cx.set_global(palette);
    cx.set_global(ActiveTheme(entry.name));
    cx.refresh_windows();
}

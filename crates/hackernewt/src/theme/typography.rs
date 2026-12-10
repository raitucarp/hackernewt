//! UI font family and base size. The size drives the window's rem, and the
//! interface sizes its text in rems, so one number scales everything.

use gpui_kit::{App, Global, SharedString};

use crate::state::AppState;

pub const SYSTEM_FONT: &str = ".SystemUIFont";
/// The reading font's first choice: post text in the interface font.
pub const SAME_FONT: &str = ".SameAsInterface";
pub const DEFAULT_SIZE: f32 = 14.;
pub const MIN_SIZE: f32 = 11.;
pub const MAX_SIZE: f32 = 20.;

const FAMILY_KEY: &str = "font_family";
const MONO_KEY: &str = "font_family_mono";
const SIZE_KEY: &str = "font_size";
const READING_KEY: &str = "font_family_reading";

#[derive(Debug, Clone, PartialEq)]
pub struct Typography {
    pub family: SharedString,
    /// Code blocks; empty means the kit's default monospace font.
    pub mono: SharedString,
    /// Posts and comments; [`SAME_FONT`] means the interface font.
    pub reading: SharedString,
    pub size: f32,
}

impl Global for Typography {}

impl Default for Typography {
    fn default() -> Self {
        Self { family: SYSTEM_FONT.into(), mono: SharedString::default(), reading: SAME_FONT.into(), size: DEFAULT_SIZE }
    }
}

impl Typography {
    pub fn get(cx: &App) -> &Self {
        cx.global::<Self>()
    }

    /// The saved choice, or the defaults.
    pub fn restore(cx: &App) -> Self {
        let store = AppState::hub(cx).store();
        let family: Option<String> = store.setting(FAMILY_KEY);
        let mono: Option<String> = store.setting(MONO_KEY);
        let size: Option<f32> = store.setting(SIZE_KEY);
        let reading: Option<String> = store.setting(READING_KEY);
        Self {
            family: family.filter(|f| !f.is_empty()).map(Into::into).unwrap_or_else(|| SYSTEM_FONT.into()),
            mono: mono.unwrap_or_default().into(),
            reading: reading.filter(|f| !f.is_empty()).map(Into::into).unwrap_or_else(|| SAME_FONT.into()),
            size: size.unwrap_or(DEFAULT_SIZE).clamp(MIN_SIZE, MAX_SIZE),
        }
    }

    pub fn save(&self, cx: &App) {
        let store = AppState::hub(cx).store();
        let _ = store.set_setting(FAMILY_KEY, &self.family.to_string());
        let _ = store.set_setting(MONO_KEY, &self.mono.to_string());
        let _ = store.set_setting(SIZE_KEY, &self.size);
        let _ = store.set_setting(READING_KEY, &self.reading.to_string());
    }

    /// The family post text is set in, when it differs from the interface's.
    pub fn reading_family(&self) -> Option<SharedString> {
        (self.reading.as_ref() != SAME_FONT && !self.reading.is_empty()).then(|| self.reading.clone())
    }
}

/// Text `by` px bigger or smaller, or back to the default size with `None`
/// (the font stays). Saves and applies it; the size it ends up at.
pub fn step(by: Option<f32>, cx: &mut App) -> f32 {
    let mut next = Typography::get(cx).clone();
    next.size = by.map_or(DEFAULT_SIZE, |by| next.size + by).clamp(MIN_SIZE, MAX_SIZE);
    if &next != Typography::get(cx) {
        super::set_typography(next.clone(), cx);
    }
    next.size
}

/// Human label for a family name.
pub fn label(family: &str) -> SharedString {
    match family {
        SYSTEM_FONT => "System UI".into(),
        SAME_FONT => "Same as interface".into(),
        "" => "Default monospace".into(),
        other => SharedString::from(other.to_string()),
    }
}

/// Installed families, led by `first` (the "default" entry).
pub fn families(first: &str, cx: &App) -> Vec<SharedString> {
    let mut names = cx.text_system().all_font_names();
    names.retain(|name| !name.starts_with('.') && !name.starts_with('@'));
    names.sort_by_key(|name| name.to_lowercase());
    names.dedup();
    std::iter::once(SharedString::from(first.to_string())).chain(names.into_iter().map(SharedString::from)).collect()
}

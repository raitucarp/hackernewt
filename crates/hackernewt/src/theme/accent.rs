//! Your own accent colour, over any theme: one of a few swatches, each
//! with a shade for dark themes and one for light, chosen so white text
//! on it stays readable. None keeps the theme's own accent.

use gpui_kit::{App, Global, Hsla, rgb};

use super::Palette;

const KEY: &str = "accent";

/// Name, dark-theme shade, light-theme shade.
pub const SWATCHES: [(&str, u32, u32); 6] = [
    ("Ember", 0xF76B2A, 0xE85A1C),
    ("Ocean", 0x3B82F6, 0x2563EB),
    ("Teal", 0x14B8A6, 0x0D9488),
    ("Violet", 0x8B5CF6, 0x7C3AED),
    ("Rose", 0xF43F5E, 0xE11D48),
    ("Forest", 0x22C55E, 0x16A34A),
];

/// The chosen swatch, once read from the setting.
struct Chosen(Option<String>);

impl Global for Chosen {}

/// The chosen swatch's name, if any.
pub fn chosen(cx: &mut App) -> Option<String> {
    if !cx.has_global::<Chosen>() {
        let saved = crate::state::AppState::hub(cx).store().setting(KEY);
        cx.set_global(Chosen(saved));
    }
    cx.global::<Chosen>().0.clone()
}

/// The chosen swatch, for showing which one is picked.
pub fn picked(cx: &App) -> Option<String> {
    cx.try_global::<Chosen>().and_then(|c| c.0.clone())
}

/// Demo mode: `"accent": "Ocean"`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    if let Some(name) = app.get("accent").and_then(|v| v.as_str()) {
        super::set_accent(Some(name), cx);
    }
}

/// Choose swatch `name`, or None; saved unless in the demo.
pub fn choose(name: Option<&str>, cx: &mut App) {
    if crate::demo::get(cx).is_none() {
        let _ = crate::state::AppState::hub(cx).store().set_setting(KEY, &name);
    }
    cx.set_global(Chosen(name.map(String::from)));
}

/// The shade of swatch `name` for a dark or light theme.
pub fn shade(name: &str, dark: bool) -> Option<Hsla> {
    SWATCHES.iter().find(|(n, ..)| *n == name).map(|(_, d, l)| rgb(if dark { *d } else { *l }).into())
}

/// `palette` with the chosen accent in place of the theme's.
pub fn over(mut palette: Palette, chosen: Option<&str>) -> Palette {
    if let Some(color) = chosen.and_then(|name| shade(name, palette.dark)) {
        palette.ember = color;
    }
    palette
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_swatch_replaces_only_the_accent() {
        let dark = Palette::dark();
        let ocean = over(dark, Some("Ocean"));
        assert_eq!(ocean.ember, rgb(0x3B82F6).into());
        assert_eq!(over(Palette::light(), Some("Ocean")).ember, rgb(0x2563EB).into());
        assert_eq!((ocean.lagoon, ocean.text), (dark.lagoon, dark.text));
        assert_eq!(over(dark, None).ember, dark.ember);
        assert_eq!(over(dark, Some("Nope")).ember, dark.ember);
    }
}

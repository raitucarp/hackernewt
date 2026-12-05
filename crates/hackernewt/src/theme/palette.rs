//! Colour tokens. The defaults ("Ember Night" / "Ember Day") use HackerNewt's
//! own ember orange — warmer and slightly redder than Hacker News' #FF6600 —
//! paired with amber and rose. Theme files override any token (see `spec`).

use gpui_kit::{App, Global, Hsla, rgb};

fn hex(value: u32) -> Hsla {
    rgb(value).into()
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    /// Brand accent #F76B2A (hue 19.6°, vs HN's 24°).
    pub ember: Hsla,
    pub amber: Hsla,
    pub rose: Hsla,
    pub lagoon: Hsla,
    pub violet: Hsla,
    /// Window background, top and bottom of its gradient.
    pub bg_top: Hsla,
    pub bg_bottom: Hsla,
    /// Panels and cards.
    pub surface: Hsla,
    pub surface_hover: Hsla,
    pub surface_sunken: Hsla,
    pub border: Hsla,
    pub hairline: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub subtle: Hsla,
    pub on_accent: Hsla,
    pub live: Hsla,
}

impl Global for Palette {}

impl Palette {
    pub fn get(cx: &App) -> &Palette {
        cx.global::<Palette>()
    }

    pub fn dark() -> Self {
        Self {
            dark: true,
            ember: hex(0xF76B2A),
            amber: hex(0xFFB547),
            rose: hex(0xF43F6E),
            lagoon: hex(0x2DD4BF),
            violet: hex(0x8B7CF6),
            bg_top: hex(0x111318),
            bg_bottom: hex(0x0B0C10),
            surface: hex(0x16181E),
            surface_hover: hex(0x1D2028),
            surface_sunken: hex(0x101216),
            border: hex(0x272A33),
            hairline: hex(0x1F222A),
            text: hex(0xECEDF0),
            muted: hex(0x8D92A1),
            subtle: hex(0x5D6270),
            on_accent: hex(0xFFFFFF),
            live: hex(0x34D399),
        }
    }

    pub fn light() -> Self {
        Self {
            dark: false,
            ember: hex(0xE85A1C),
            amber: hex(0xF29A1F),
            rose: hex(0xE11D5A),
            lagoon: hex(0x0F9F8F),
            violet: hex(0x6D5AE6),
            bg_top: hex(0xFBF8F6),
            bg_bottom: hex(0xF2F3F6),
            surface: hex(0xFFFFFF),
            surface_hover: hex(0xF6F6F8),
            surface_sunken: hex(0xF1F2F5),
            border: hex(0xE4E5EA),
            hairline: hex(0xEEEFF2),
            text: hex(0x101217),
            muted: hex(0x5C6170),
            subtle: hex(0x9095A3),
            on_accent: hex(0xFFFFFF),
            live: hex(0x10B981),
        }
    }
}

//! Theme files, IDE style: a JSON document with a name, an appearance and
//! colour tokens. Every token is optional; missing ones inherit from the
//! default palette of the same appearance, so a theme can be a few lines.
//!
//! ```json
//! { "name": "My Theme", "appearance": "dark",
//!   "colors": { "accent": "#22C3E6", "background_top": "#0C1424" } }
//! ```

use std::collections::BTreeMap;

use gpui_kit::{Hsla, Rgba};
use serde::{Deserialize, Serialize};

use super::palette::Palette;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    Dark,
    Light,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeFile {
    pub name: String,
    pub appearance: Appearance,
    #[serde(default)]
    pub colors: BTreeMap<String, String>,
}

/// Token names, in the order a template lists them.
pub const TOKENS: [&str; 17] = [
    "accent",
    "gradient_start",
    "gradient_end",
    "teal",
    "violet",
    "live",
    "background_top",
    "background_bottom",
    "surface",
    "surface_hover",
    "surface_sunken",
    "border",
    "hairline",
    "text",
    "text_muted",
    "text_subtle",
    "on_accent",
];

fn slot<'a>(p: &'a mut Palette, token: &str) -> Option<&'a mut Hsla> {
    Some(match token {
        "accent" => &mut p.ember,
        "gradient_start" => &mut p.amber,
        "gradient_end" => &mut p.rose,
        "teal" => &mut p.lagoon,
        "violet" => &mut p.violet,
        "live" => &mut p.live,
        "background_top" => &mut p.bg_top,
        "background_bottom" => &mut p.bg_bottom,
        "surface" => &mut p.surface,
        "surface_hover" => &mut p.surface_hover,
        "surface_sunken" => &mut p.surface_sunken,
        "border" => &mut p.border,
        "hairline" => &mut p.hairline,
        "text" => &mut p.text,
        "text_muted" => &mut p.muted,
        "text_subtle" => &mut p.subtle,
        "on_accent" => &mut p.on_accent,
        _ => return None,
    })
}

/// `#RGB`, `#RRGGBB` or `#RRGGBBAA`.
pub fn parse_color(value: &str) -> Option<Hsla> {
    let hex = value.trim().strip_prefix('#')?;
    let full = match hex.len() {
        3 => hex.chars().flat_map(|c| [c, c]).collect::<String>() + "ff",
        6 => format!("{hex}ff"),
        8 => hex.to_string(),
        _ => return None,
    };
    let bits = u32::from_str_radix(&full, 16).ok()?;
    let channel = |shift: u32| ((bits >> shift) & 0xff) as f32 / 255.;
    Some(Rgba { r: channel(24), g: channel(16), b: channel(8), a: channel(0) }.into())
}

pub fn format_color(color: Hsla) -> String {
    let c: Rgba = color.into();
    let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
    let rgb = format!("#{:02X}{:02X}{:02X}", byte(c.r), byte(c.g), byte(c.b));
    if byte(c.a) == 255 { rgb } else { format!("{rgb}{:02X}", byte(c.a)) }
}

impl ThemeFile {
    pub fn parse(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    /// The palette with this file's colours laid over the default for its
    /// appearance, plus a note for every token that could not be used.
    pub fn palette(&self) -> (Palette, Vec<String>) {
        let mut palette = match self.appearance {
            Appearance::Dark => Palette::dark(),
            Appearance::Light => Palette::light(),
        };
        let mut problems = Vec::new();
        for (token, value) in &self.colors {
            match (parse_color(value), slot(&mut palette, token)) {
                (Some(color), Some(target)) => *target = color,
                (None, Some(_)) => problems.push(format!("{}: \"{value}\" is not a #hex colour", self.name)),
                (_, None) => problems.push(format!("{}: unknown token \"{token}\"", self.name)),
            }
        }
        (palette, problems)
    }

    /// A complete file for `palette`, to start a custom theme from.
    pub fn template(name: &str, palette: &Palette) -> Self {
        let mut copy = *palette;
        let colors = TOKENS.iter().filter_map(|token| Some((token.to_string(), format_color(*slot(&mut copy, token)?)))).collect();
        let appearance = if palette.dark { Appearance::Dark } else { Appearance::Light };
        Self { name: name.to_string(), appearance, colors }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_round_trip() {
        let c = parse_color("#F76B2A").unwrap();
        assert_eq!(format_color(c), "#F76B2A");
        assert_eq!(format_color(parse_color("#fff").unwrap()), "#FFFFFF");
        assert_eq!(format_color(parse_color("#00000080").unwrap()), "#00000080");
        assert!(parse_color("F76B2A").is_none());
    }

    #[test]
    fn partial_theme_inherits_and_reports() {
        let file = ThemeFile::parse(r##"{"name":"T","appearance":"light","colors":{"accent":"#112233","nope":"#000","text":"red"}}"##).unwrap();
        let (palette, problems) = file.palette();
        assert!(!palette.dark);
        assert_eq!(format_color(palette.ember), "#112233");
        assert_eq!(problems.len(), 2);
    }

    #[test]
    fn template_lists_every_token() {
        let file = ThemeFile::template("X", &Palette::dark());
        assert_eq!(file.colors.len(), TOKENS.len());
        assert_eq!(file.palette().0.ember, Palette::dark().ember);
    }
}

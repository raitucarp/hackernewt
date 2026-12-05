//! User avatars from <https://www.dicebear.com/> (API 9.x), fully
//! configurable: every collection, and every option the collections share.
//! Style-specific options (eyes, hair, colours, …) are kept per style in
//! [`AvatarSpec::options`]; [`AvatarSpec::extra`] takes any raw query.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use url::form_urlencoded::Serializer;

use crate::avatar_options::{self, StyleOptions};

/// Every DiceBear 9.x collection, by URL name.
pub const STYLES: &[&str] = &[
    "adventurer",
    "adventurer-neutral",
    "avataaars",
    "avataaars-neutral",
    "big-ears",
    "big-ears-neutral",
    "big-smile",
    "bottts",
    "bottts-neutral",
    "croodles",
    "croodles-neutral",
    "dylan",
    "fun-emoji",
    "glass",
    "icons",
    "identicon",
    "initials",
    "lorelei",
    "lorelei-neutral",
    "micah",
    "miniavs",
    "notionists",
    "notionists-neutral",
    "open-peeps",
    "personas",
    "pixel-art",
    "pixel-art-neutral",
    "rings",
    "shapes",
    "thumbs",
];

/// How the square behind the figure is filled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Background {
    /// Transparent; the app's own tint shows through.
    None,
    Solid,
    Gradient,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AvatarSpec {
    pub style: String,
    pub background: Background,
    /// Hex colours without `#`; DiceBear picks one per seed. Empty: the
    /// collection's own palette.
    pub colors: Vec<String>,
    /// Gradient angle, 0–360.
    pub background_rotation: u16,
    /// Corner radius, 0 (square) – 50 (circle).
    pub radius: u8,
    /// Figure size in percent, 0–200.
    pub scale: u16,
    /// Figure rotation in degrees, 0–360.
    pub rotate: u16,
    pub flip: bool,
    /// Figure offset in percent, -100–100.
    pub translate_x: i8,
    pub translate_y: i8,
    /// Clip the figure to the square.
    pub clip: bool,
    /// Style-specific choices, by style, so each style keeps its own.
    pub options: BTreeMap<String, StyleOptions>,
    /// Extra query, e.g. `eyes=variant01,variant02&mouthProbability=50`.
    pub extra: String,
}

impl Default for AvatarSpec {
    fn default() -> Self {
        Self {
            style: "thumbs".into(),
            background: Background::Gradient,
            colors: Vec::new(),
            background_rotation: 0,
            radius: 50,
            scale: 100,
            rotate: 0,
            flip: false,
            translate_x: 0,
            translate_y: 0,
            clip: true,
            options: BTreeMap::new(),
            extra: String::new(),
        }
    }
}

impl AvatarSpec {
    /// PNG URL for `seed` (a username), `size` pixels square.
    pub fn url(&self, seed: &str, size: u32) -> String {
        let style = if STYLES.contains(&self.style.as_str()) { self.style.as_str() } else { "thumbs" };
        let mut q = Serializer::new(String::new());
        q.append_pair("seed", seed).append_pair("size", &size.to_string());
        let defaults = Self::default();
        if self.radius != 0 {
            q.append_pair("radius", &self.radius.min(50).to_string());
        }
        match self.background {
            Background::None => {}
            Background::Solid => {
                q.append_pair("backgroundType", "solid");
            }
            Background::Gradient => {
                q.append_pair("backgroundType", "gradientLinear");
                if self.background_rotation != 0 {
                    q.append_pair("backgroundRotation", &self.background_rotation.min(360).to_string());
                }
            }
        }
        let colors: Vec<&str> = self.colors.iter().map(|c| c.trim_start_matches('#')).filter(|c| is_hex(c)).collect();
        if self.background != Background::None && !colors.is_empty() {
            q.append_pair("backgroundColor", &colors.join(","));
        }
        if self.background == Background::None {
            q.append_pair("backgroundColor", "transparent");
        }
        if self.scale != defaults.scale {
            q.append_pair("scale", &self.scale.min(200).to_string());
        }
        if self.rotate != 0 {
            q.append_pair("rotate", &self.rotate.min(360).to_string());
        }
        if self.flip {
            q.append_pair("flip", "true");
        }
        if self.translate_x != 0 {
            q.append_pair("translateX", &self.translate_x.clamp(-100, 100).to_string());
        }
        if self.translate_y != 0 {
            q.append_pair("translateY", &self.translate_y.clamp(-100, 100).to_string());
        }
        if !self.clip {
            q.append_pair("clip", "false");
        }
        if let Some(options) = self.options.get(style) {
            avatar_options::append(&mut q, options);
        }
        for (key, value) in url::form_urlencoded::parse(self.extra.trim().as_bytes()) {
            if !key.is_empty() && key != "seed" && key != "size" {
                q.append_pair(&key, &value);
            }
        }
        format!("https://api.dicebear.com/9.x/{style}/png?{}", q.finish())
    }
}

fn is_hex(c: &str) -> bool {
    matches!(c.len(), 3 | 6 | 8) && c.chars().all(|ch| ch.is_ascii_hexdigit())
}

/// The default look, for callers without a spec.
pub fn dicebear_png(seed: &str, size: u32) -> String {
    AvatarSpec::default().url(seed, size)
}

#[cfg(test)]
#[path = "avatar_tests.rs"]
mod tests;

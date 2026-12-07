//! Profile banners: a soft two-colour wash with a quiet pattern over it,
//! both picked from the user's name. Every profile gets its own look, and a
//! name always gets the same one.

mod paint;

use gpui_kit::prelude::*;
use gpui_kit::{Div, Hsla, canvas, div, hsla, linear_color_stop, linear_gradient, px};

use crate::theme::Palette;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    Stripes,
    Dots,
    Rings,
    Waves,
    Peaks,
    Crosses,
}

const PATTERNS: [Pattern; 6] = [Pattern::Stripes, Pattern::Dots, Pattern::Rings, Pattern::Waves, Pattern::Peaks, Pattern::Crosses];

/// What one name's banner looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// First wash colour's hue, 0..1.
    pub hue: f32,
    /// How far the second colour's hue turns from the first.
    pub turn: f32,
    pub angle: f32,
    pub pattern: Pattern,
    pub(super) seed: u64,
}

/// FNV-1a: the same on every run and platform.
fn hash(name: &str) -> u64 {
    name.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}

impl Look {
    pub fn of(name: &str) -> Self {
        let h = hash(name);
        Self {
            hue: (h % 360) as f32 / 360.,
            turn: (25 + (h >> 9) % 70) as f32 / 360.,
            angle: (60 + (h >> 17) % 120) as f32,
            pattern: PATTERNS[((h >> 27) % PATTERNS.len() as u64) as usize],
            seed: h | 1,
        }
    }

    /// The wash: muted in both themes, so the avatar and name stay on top.
    pub fn colors(&self, dark: bool) -> (Hsla, Hsla) {
        let (s, l, step) = if dark { (0.38, 0.27, 0.07) } else { (0.5, 0.82, -0.06) };
        (hsla(self.hue, s, l, 1.), hsla((self.hue + self.turn).fract(), s, l + step, 1.))
    }

    /// The pattern's colour: a lighter (dark theme) or deeper (light theme)
    /// shade of the wash, barely there.
    pub(super) fn ink(&self, dark: bool) -> Hsla {
        if dark { hsla(self.hue, 0.5, 0.75, 0.10) } else { hsla(self.hue, 0.45, 0.32, 0.10) }
    }
}

/// `name`'s banner, `height` tall and as wide as its parent.
pub fn banner(name: &str, height: f32, p: &Palette) -> Div {
    let look = Look::of(name);
    let (a, b) = look.colors(p.dark);
    let ink = look.ink(p.dark);
    div()
        .relative()
        .w_full()
        .h(px(height))
        .flex_none()
        .overflow_hidden()
        .bg(linear_gradient(look.angle, linear_color_stop(a, 0.), linear_color_stop(b, 1.)))
        .child(canvas(|_, _, _| {}, move |bounds, _, window, _| paint::paint(look, ink, bounds, window)).absolute().top_0().left_0().size_full())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_always_gets_the_same_look() {
        assert_eq!(Look::of("mirelle"), Look::of("mirelle"));
        let looks: Vec<Look> = ["mirelle", "tamsin_k", "jun_ito", "oskarv", "brannoch", "rhea_m"].iter().map(|n| Look::of(n)).collect();
        // Different names spread over several patterns and hues.
        let patterns: std::collections::HashSet<_> = looks.iter().map(|l| l.pattern as u8).collect();
        assert!(patterns.len() >= 3, "{looks:?}");
        assert!(looks.iter().all(|l| (0. ..1.).contains(&l.hue)));
    }
}

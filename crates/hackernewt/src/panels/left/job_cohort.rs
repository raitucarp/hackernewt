//! A YC batch as a small chip: a season glyph (snowflake, sprout, sun,
//! leaf) and the batch code, tinted with a quiet colour for the season that
//! shifts a little from year to year. Low contrast on purpose: it tells
//! batches apart at a glance without pulling the eye from the role.

use gpui_kit::prelude::*;
use gpui_kit::{Div, Hsla, div, hsla, px};
use hn_jobs::{Cohort, Season};

use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};

pub fn icon(season: Season) -> AppIcon {
    match season {
        Season::Winter => AppIcon::Snowflake,
        Season::Spring => AppIcon::Sprout,
        Season::Summer => AppIcon::Sun,
        Season::Fall => AppIcon::Leaf,
        Season::Other(_) => AppIcon::Sparkles,
    }
}

/// The season's hue (0..1), nudged by the year so neighbouring batches of
/// one season still differ slightly.
pub fn hue(cohort: Cohort) -> f32 {
    let base: f32 = match cohort.season {
        Season::Winter => 205.,
        Season::Spring => 135.,
        Season::Summer => 42.,
        Season::Fall => 18.,
        Season::Other(_) => 275.,
    };
    let nudge = (cohort.year % 5) as f32 * 4. - 8.;
    ((base + nudge).rem_euclid(360.)) / 360.
}

/// (text, fill, border) for the chip in the current theme.
fn tones(cohort: Cohort, p: &Palette) -> (Hsla, Hsla, Hsla) {
    let h = hue(cohort);
    if p.dark {
        (hsla(h, 0.42, 0.74, 1.), hsla(h, 0.45, 0.6, 0.10), hsla(h, 0.45, 0.6, 0.22))
    } else {
        (hsla(h, 0.45, 0.36, 1.), hsla(h, 0.5, 0.5, 0.08), hsla(h, 0.5, 0.45, 0.22))
    }
}

/// The batch chip: the season glyph and `YC W25`.
pub fn chip(cohort: Cohort, p: &Palette) -> Div {
    let (text, fill, border) = tones(cohort, p);
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .px(px(6.))
        .h(px(18.))
        .rounded(px(5.))
        .bg(fill)
        .border_1()
        .border_color(border)
        .text_color(text)
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .child(glyph(icon(cohort.season), 11., text))
        .child(format!("YC {}", cohort.code()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seasons_differ_and_years_nudge() {
        let at = |season, year| hue(Cohort { season, year });
        assert_ne!(at(Season::Winter, 2025), at(Season::Summer, 2025));
        assert_ne!(at(Season::Winter, 2024), at(Season::Winter, 2025));
        // The nudge stays small: winter is still blue, summer still amber.
        assert!((at(Season::Winter, 2023) * 360. - 205.).abs() <= 8.);
        assert_eq!(icon(Season::Fall), AppIcon::Leaf);
    }
}

//! Light or dark by itself: following the system's appearance, or by the
//! clock (light from one hour, dark from another). It switches to your last
//! light or dark theme only when the wanted side changes, so flipping the
//! theme by hand holds until the next change.

use std::time::Duration;

use gpui_kit::{App, Global, WindowAppearance};
use serde::{Deserialize, Serialize};

use crate::state::prefs;

const EVERY: Duration = Duration::from_secs(30);

/// How the theme picks light or dark.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "by")]
pub enum Auto {
    /// Only when you choose.
    #[default]
    Manual,
    /// As the system's appearance is.
    System,
    /// Light from `light` o'clock, dark from `dark` o'clock (local).
    Clock { light: u8, dark: u8 },
}

impl Auto {
    pub const CLOCK: Auto = Auto::Clock { light: 7, dark: 19 };
}

/// Whether the clock says dark at `hour`, light starting at `light` and
/// dark at `dark` (either may come first in the day).
pub fn dark_at(hour: u8, light: u8, dark: u8) -> bool {
    match light.cmp(&dark) {
        std::cmp::Ordering::Less => !(light..dark).contains(&hour),
        std::cmp::Ordering::Greater => (dark..light).contains(&hour),
        std::cmp::Ordering::Equal => false,
    }
}

/// The side wanted now, or `None` when it's up to you.
fn wanted(cx: &App) -> Option<bool> {
    match prefs::get(cx).theme_auto {
        Auto::Manual => None,
        Auto::System => Some(matches!(cx.window_appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark)),
        Auto::Clock { light, dark } => Some(dark_at(jiff::ZonedDateTime::now().hour() as u8, light, dark)),
    }
}

/// The side wanted when last looked.
#[derive(Default)]
struct Last(Option<bool>);

impl Global for Last {}

/// Look now: switch when the wanted side changed since the last look (or
/// right away after the setting changes, via [`now`]).
fn check(cx: &mut App) {
    let want = wanted(cx);
    let last = cx.try_global::<Last>().and_then(|l| l.0);
    cx.set_global(Last(want));
    if let Some(dark) = want
        && Some(dark) != last
        && dark != super::is_dark(cx)
    {
        super::toggle(cx);
    }
}

/// Apply the setting at once (after it changed).
pub fn now(cx: &mut App) {
    cx.set_global(Last(None));
    check(cx);
}

pub fn start(cx: &mut App) {
    check(cx);
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(EVERY).await;
            cx.update(check);
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::dark_at;

    #[test]
    fn clock_runs_past_midnight() {
        assert!(!dark_at(12, 7, 19));
        assert!(dark_at(19, 7, 19));
        assert!(dark_at(3, 7, 19));
        // Light from 20:00 to 6:00, oddly.
        assert!(dark_at(12, 20, 6));
        assert!(!dark_at(23, 20, 6));
    }
}

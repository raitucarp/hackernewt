//! One site of History: clicking a site under "Top sites" lists only the
//! stories from it, with a bar above them to name it, open its page, or
//! show every site again. Clicking the same site again does that too. It
//! works with a picked day, and with words in the filter.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Global, Window, div, px};

use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::util::format::noun;

/// The site History is showing, if only one.
#[derive(Default)]
struct Picked(Option<String>);

impl Global for Picked {}

/// The site picked under Top sites, if any.
pub(super) fn picked(cx: &App) -> Option<String> {
    cx.try_global::<Picked>().and_then(|p| p.0.clone())
}

/// Show only `site`, or every site again when it's already the one shown.
pub(super) fn pick(site: Option<String>, window: &mut Window, cx: &mut App) {
    let site = site.filter(|s| picked(cx).as_deref() != Some(s.as_str()));
    cx.set_global(Picked(site));
    window.refresh();
}

/// Whether a story at `domain` belongs to `site`.
pub(super) fn from(domain: Option<&str>, site: &str) -> bool {
    domain.is_some_and(|d| d.eq_ignore_ascii_case(site))
}

/// "fernhollow.dev · 6 stories", its page, and a way back to every site.
pub(super) fn bar(site: &str, count: usize, p: &Palette) -> AnyElement {
    let said = match count {
        0 => "nothing from it matches".to_string(),
        n => format!("{n} {}", noun(n, "story", "stories")),
    };
    let go = site.to_string();
    div()
        .id("history-site")
        .mx(px(12.))
        .mb(px(8.))
        .px(px(14.))
        .py(px(10.))
        .flex()
        .items_center()
        .gap(px(10.))
        .rounded(px(12.))
        .bg(gradient::with_alpha(p.lagoon, 0.14))
        .child(glyph(AppIcon::Globe, 14., p.lagoon))
        .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(site.to_string()))
        .child(div().flex_1().text_xs().text_color(p.muted).child(said))
        .child(crate::ui::pill::pill("history-site-page", "Site page", AppIcon::Link, false, p).on_click(move |_, _, cx| AppState::go(Route::Domain(go.clone()), cx)))
        .child(crate::ui::pill::pill("history-site-all", "Every site", AppIcon::WinClose, false, p).on_click(|_, window, cx| pick(None, window, cx)))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_story_belongs_to_its_own_site() {
        assert!(super::from(Some("Fernhollow.dev"), "fernhollow.dev"));
        assert!(!super::from(Some("a.com"), "fernhollow.dev"));
        assert!(!super::from(None, "fernhollow.dev"));
    }
}

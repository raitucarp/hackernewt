//! Your reading from a site, on its page: how many of its stories you
//! opened, when you last did, about how long its articles took, and how
//! many you saved; or that you haven't read it yet. From History, so it
//! stays on this computer.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div, px};

use crate::state::{AppState, Route, collections, reading, reading_time};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;
use crate::util::format::noun;
use crate::util::time;

#[derive(Debug, Default, PartialEq)]
pub struct Yours {
    pub read: usize,
    pub last: Option<i64>,
    pub minutes: usize,
    pub saved: usize,
}

/// From `visits`: when each story was read, its site and its article's
/// minutes; `saved` holds the sites of the saved stories.
pub fn of(site: &str, visits: &[(i64, Option<String>, Option<usize>)], saved: &[Option<String>]) -> Yours {
    let mine: Vec<_> = visits.iter().filter(|v| v.1.as_deref() == Some(site)).collect();
    Yours {
        read: mine.len(),
        last: mine.iter().map(|v| v.0).max(),
        minutes: mine.iter().filter_map(|v| v.2).sum(),
        saved: saved.iter().filter(|s| s.as_deref() == Some(site)).count(),
    }
}

/// The line, under the site's stats.
pub fn line(site: &str, p: &Palette, cx: &App) -> AnyElement {
    let store = AppState::items(cx).read(cx);
    let visits: Vec<_> = reading::history(cx)
        .into_iter()
        .map(|(id, m)| {
            let item = store.get(id);
            (m.at, item.and_then(|i| i.domain()), item.and_then(|i| reading_time::article(i, cx)))
        })
        .collect();
    let saved: Vec<Option<String>> = collections::library(cx).all().iter().map(|b| store.get(b.id).and_then(|i| i.domain())).collect();
    let yours = of(site, &visits, &saved);
    let said = match yours.last {
        None => "You haven't read anything from this site yet.".to_string(),
        Some(last) => {
            let mut parts = vec![format!("You've read {} {} from this site", yours.read, noun(yours.read, "story", "stories")), format!("last read {}", time::ago_phrase(last))];
            if yours.minutes > 0 {
                parts.push(format!("about {} min of articles", yours.minutes));
            }
            if yours.saved > 0 {
                parts.push(format!("{} saved", yours.saved));
            }
            parts.join(" · ")
        }
    };
    let query = site.to_string();
    let reads = super::domain_reads::toggle(site, yours.read, p, cx);
    let row = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(12.))
        .py(px(8.))
        .rounded(px(12.))
        .bg(gradient::with_alpha(p.lagoon, 0.07))
        .text_sm()
        .text_color(p.muted)
        .child(glyph(AppIcon::Clock, 14., p.lagoon))
        .child(div().flex_1().child(said))
        .when(yours.read > 0, |el| {
            el.child(pill("domain-yours-history", "In History", AppIcon::Clock, false, p).on_click(move |_, _, cx| {
                crate::panels::center::history::search_for(&query, cx);
                AppState::go(Route::History, cx);
            }))
            .child(reads)
        });
    div().flex().flex_col().gap(px(8.)).child(row).children(super::domain_reads::list(site, p, cx)).into_any_element()
}

#[cfg(test)]
mod tests {
    #[test]
    fn counts_your_reading_from_a_site() {
        let site = |s: &str| Some(s.to_string());
        let visits = [(10, site("a.dev"), Some(4)), (30, site("a.dev"), None), (20, site("b.org"), Some(9)), (40, None, None)];
        let y = super::of("a.dev", &visits, &[site("a.dev"), site("b.org")]);
        assert_eq!(y, super::Yours { read: 2, last: Some(30), minutes: 4, saved: 1 });
        assert_eq!(super::of("c.io", &visits, &[]).last, None);
    }
}

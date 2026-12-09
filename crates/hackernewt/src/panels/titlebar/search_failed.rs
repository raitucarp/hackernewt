//! The search dropdown when there are no results to show because search
//! couldn't run: offline with nothing on this computer matching, or Hacker
//! News search didn't answer.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};

use super::search::SearchBox;
use crate::state::{AppState, Route};
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::offline_note::{self, button};

/// The heading and the line under it.
fn words(offline: bool) -> (&'static str, &'static str) {
    if offline {
        (
            "Search needs a connection",
            "HackerNewt is offline, and nothing on this computer matches. Saved posts, #123 and @name still open, and search runs again by itself once Hacker News answers.",
        )
    } else {
        ("Search didn't answer", "Hacker News search didn't respond. Try again in a moment.")
    }
}

pub fn render(cx: &mut Context<SearchBox>) -> AnyElement {
    let p = *Palette::get(cx);
    let offline = offline_note::offline(cx);
    let (title, line) = words(offline);
    let buttons = div().flex().gap(px(8.)).mt(px(4.)).map(|el| {
        if offline {
            el.child(button(
                "search-offline-saved",
                AppIcon::Bookmark,
                "Read saved posts",
                &p,
                cx.listener(|this, _, _, cx| {
                    this.close(cx);
                    AppState::go(Route::Saved(None), cx);
                }),
            ))
            .child(button("search-offline-check", AppIcon::Refresh, "Check now", &p, |_, _, cx| AppState::hub(cx).check_online()))
        } else {
            el.child(button("search-retry", AppIcon::Refresh, "Try again", &p, cx.listener(|this, _, _, cx| this.retry(cx))))
        }
    });
    div()
        .id("search-failed")
        .flex()
        .gap(px(12.))
        .px(px(14.))
        .py(px(14.))
        .child(div().pt(px(2.)).child(glyph(if offline { AppIcon::Offline } else { AppIcon::Search }, 18., if offline { p.rose } else { p.muted })))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(title))
                .child(div().text_xs().text_color(p.muted).child(line))
                .child(buttons),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_why_search_did_not_run() {
        assert_eq!(words(true).0, "Search needs a connection");
        assert_eq!(words(false).0, "Search didn't answer");
    }
}

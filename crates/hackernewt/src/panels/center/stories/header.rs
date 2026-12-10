//! The top of a stories page (the daily digest, your own feeds): what it
//! holds and how many, and the note when nothing matches.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px};

use super::{Listing, StoriesView};
use crate::state::prefs;
use crate::state::settings_tab::{self, SettingsTab};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;

struct Head {
    icon: AppIcon,
    title: SharedString,
    count: String,
    hint: String,
}

fn head(view: &StoriesView, cx: &App) -> Head {
    let n = view.shown.len();
    match &view.listing {
        Listing::Digest => {
            let count = match (view.loaded, n) {
                (false, _) => "Looking through the front page and Best…".to_string(),
                (true, 0) => "Nothing you missed".to_string(),
                (true, 1) => "1 top story of the last day you haven't opened".to_string(),
                (true, n) => format!("{n} top stories of the last day you haven't opened"),
            };
            let hint = match prefs::get(cx).digest_hour {
                Some(h) => format!("A notification brings it every day at {h:02}:00."),
                None => "Get it as a notification each day: Settings, Account, Daily digest.".to_string(),
            };
            Head { icon: AppIcon::News, title: "Daily digest".into(), count, hint }
        }
        Listing::Custom(id) => {
            let feed = crate::state::custom_feeds::get(id, cx);
            let count = match (view.loaded, n) {
                (false, _) => "Reading the feed…".to_string(),
                (true, 1) => "1 story matches".to_string(),
                (true, n) => format!("{n} stories match"),
            };
            let hint = feed.as_ref().map_or_else(String::new, |f| format!("{}. Updated each time you open it.", f.summary()));
            Head { icon: AppIcon::Funnel, title: feed.map_or_else(|| "Feed".into(), |f| f.name.into()), count, hint }
        }
    }
}

pub fn header(view: &StoriesView, p: &Palette, cx: &App) -> AnyElement {
    let Head { icon, title, count, hint } = head(view, cx);
    let badge = div().size(px(56.)).flex_none().flex().items_center().justify_center().rounded(px(16.)).bg(gradient::accent_soft(p, 135., 0.22)).child(glyph(icon, 26., p.ember));
    let text = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(div().text_xl().font_weight(gpui_kit::FontWeight::EXTRA_BOLD).text_color(p.text).child(title))
        .child(div().text_sm().text_color(p.muted).child(count))
        .child(div().text_xs().text_color(p.subtle).child(hint));
    let action = match &view.listing {
        Listing::Digest => {
            pill("digest-settings", "Daily notification", AppIcon::Clock, false, p).on_click(|_, _, cx| settings_tab::open(SettingsTab::Account, cx)).into_any_element()
        }
        Listing::Custom(id) => super::save::page_actions(id, p, cx),
    };
    div().flex().items_center().gap(px(14.)).px(px(20.)).pt(px(18.)).pb(px(14.)).border_b_1().border_color(p.hairline).child(badge).child(text).child(action).into_any_element()
}

/// Shown when no story matches.
pub fn empty(listing: &Listing, p: &Palette) -> AnyElement {
    let (line, more) = match listing {
        Listing::Digest => ("You've opened every top story of the last day.", "Stories you've read, and ones your filters mute, are left out."),
        Listing::Custom(_) => ("No story in the feed matches right now.", "Change its words, or look again later: the feed it narrows changes all day."),
    };
    div().px(px(20.)).py(px(16.)).flex().flex_col().gap(px(4.)).text_sm().text_color(p.muted).child(line).child(more).into_any_element()
}

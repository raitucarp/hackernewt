//! The vertical tab list on the left of Settings.

use gpui_kit::prelude::*;
use gpui_kit::{Div, SharedString, div, px};

use crate::state::settings_tab::{self, SettingsTab};
use crate::theme::Palette;
use crate::ui::credits;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

/// Icon, name and one-line description of a tab.
pub fn meta(tab: SettingsTab) -> (AppIcon, &'static str, &'static str) {
    match tab {
        SettingsTab::Appearance => (AppIcon::Palette, "Appearance", "Theme, fonts and text size."),
        SettingsTab::Account => (AppIcon::User, "Account", "Sign in to upvote and reply, and choose how the Inbox, Following and Watching reach you."),
        SettingsTab::Avatars => (AppIcon::Smile, "Avatars", "Every DiceBear style and option, previewed live."),
        SettingsTab::Filters => (AppIcon::Shield, "Mute & highlight", "Hide the stories you never want to see, and mark the ones you do."),
        SettingsTab::Data => (AppIcon::Sync, "Data & sync", "How fresh data arrives, how much is shown, and the local cache."),
        SettingsTab::Browser => (AppIcon::Browser, "Browser", "Where links open."),
        SettingsTab::Shortcuts => (AppIcon::Keyboard, "Shortcuts", "Read without touching the mouse."),
        SettingsTab::About => (AppIcon::Info, "About", "Version, updates, the author, and how to support HackerNewt."),
    }
}

fn entry(tab: SettingsTab, active: bool, p: &Palette) -> impl IntoElement {
    let (icon, label, _) = meta(tab);
    let color = if active { p.text } else { p.muted };
    div()
        .id(SharedString::from(format!("settings-tab-{label}")))
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(10.))
        .h(px(36.))
        .rounded(px(10.))
        .cursor_pointer()
        .reach(label, p)
        .text_sm()
        .text_color(color)
        .map(|el| {
            if active {
                el.bg(p.surface).border_1().border_color(p.border).font_weight(gpui_kit::FontWeight::SEMIBOLD)
            } else {
                el.hover(|el| el.bg(p.surface_hover).text_color(p.text))
            }
        })
        .on_click(move |_, _, cx| settings_tab::select(tab, cx))
        .child(glyph(icon, 16., if active { p.ember } else { p.subtle }))
        .child(label)
}

pub fn sidebar(current: SettingsTab, p: &Palette) -> Div {
    div()
        .w(px(210.))
        .flex_none()
        .h_full()
        .flex()
        .flex_col()
        .gap(px(2.))
        .p(px(12.))
        .border_r_1()
        .border_color(p.hairline)
        .child(div().px(px(10.)).pt(px(6.)).pb(px(10.)).text_xs().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.subtle).child("SETTINGS"))
        .children(SettingsTab::ALL.iter().map(|tab| entry(*tab, *tab == current, p)))
        .child(div().flex_1())
        .child(div().px(px(10.)).child(credits::byline("settings-byline", p)))
}

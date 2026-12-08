//! The action row: replies, points (an upvote when signed in), bookmark,
//! watch (stories), open link, copy link, open on HN.

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClipboardItem, Hsla, SharedString, div, px};
use hn_api::{Item, ItemKind, endpoints};

use crate::state::{AppState, Route, account, collections, reading, watching};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::util::format;

enum Act {
    Thread(u64),
    Open(String),
    /// Open a story's link and remember it as read.
    Visit(Box<Item>, String),
    Copy(String),
    Vote(u64),
    SignIn,
    Bookmark(Box<Item>),
    Watch(Box<Item>),
}

#[allow(clippy::too_many_arguments)]
fn action(key: &SharedString, slot: &str, icon: AppIcon, label: Option<String>, tip: &'static str, hue: Hsla, act: Act, p: &Palette) -> AnyElement {
    action_lit(key, slot, icon, label, tip, hue, act, false, p)
}

#[allow(clippy::too_many_arguments)]
fn action_lit(key: &SharedString, slot: &str, icon: AppIcon, label: Option<String>, tip: &'static str, hue: Hsla, act: Act, lit: bool, p: &Palette) -> AnyElement {
    let muted = if lit { hue } else { p.muted };
    div()
        .id(SharedString::from(format!("{key}-{slot}")))
        .group(SharedString::from(format!("{key}-{slot}-g")))
        .flex()
        .items_center()
        .gap(px(4.))
        .pr(px(6.))
        .rounded_full()
        .cursor_pointer()
        .text_xs()
        .text_color(muted)
        .hover(|el| el.text_color(hue))
        .tooltip(move |window, cx| Tooltip::new(tip).build(window, cx))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            match &act {
                Act::Thread(id) => AppState::go(Route::Item(*id), cx),
                Act::Open(url) => crate::util::browser::open(url, cx),
                Act::Visit(story, url) => {
                    reading::mark_read(story, cx);
                    crate::util::browser::open(url, cx);
                }
                Act::Copy(url) => cx.write_to_clipboard(ClipboardItem::new_string(url.clone())),
                Act::Vote(id) => account::toggle_vote(*id, cx),
                Act::SignIn => crate::state::settings_tab::open(crate::state::settings_tab::SettingsTab::Account, cx),
                Act::Bookmark(item) => {
                    let done = collections::toggle_bookmark(item, cx);
                    window.push_notification(done, cx);
                }
                Act::Watch(item) => {
                    let said = watching::toggle(item, cx);
                    window.push_notification(said, cx);
                }
            }
        })
        .child(
            div()
                .size(px(30.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .group_hover(SharedString::from(format!("{key}-{slot}-g")), |el| el.bg(gradient::with_alpha(hue, 0.14)))
                .child(glyph(icon, 15.5, muted)),
        )
        .when_some(label, |el, label| el.child(label))
        .into_any_element()
}

/// `signed_in` turns points into an upvote; `voted` lights the arrow,
/// `saved` the bookmark and `watched` the eye (`None`: can't be watched).
pub fn action_bar(item: &Item, key: &SharedString, signed_in: bool, voted: bool, saved: bool, watched: Option<bool>, p: &Palette) -> AnyElement {
    let replies = if item.kind == ItemKind::Comment { item.kids.len() as i64 } else { item.descendants };
    let web = endpoints::item_web(item.id);
    div()
        .flex()
        .items_center()
        .justify_between()
        .max_w(px(460.))
        .mt(px(4.))
        .ml(px(-8.))
        .child(action(key, "reply", AppIcon::Comment, Some(format::compact(replies)), "Open thread", p.lagoon, Act::Thread(item.id), p))
        .map(|el| {
            let points = (item.kind != ItemKind::Comment).then(|| format::compact(item.score));
            let (tip, act) = match (signed_in, voted) {
                (true, true) => ("Take back your upvote", Act::Vote(item.id)),
                (true, false) => ("Upvote", Act::Vote(item.id)),
                (false, _) => ("Sign in to vote", Act::SignIn),
            };
            el.child(action_lit(key, "points", AppIcon::Upvote, points, tip, p.ember, act, voted, p))
        })
        .when_some(item.url.clone(), |el, url| el.child(action(key, "open", AppIcon::External, None, "Open link in browser", p.violet, Act::Visit(Box::new(item.clone()), url), p)))
        .map(|el| {
            let (icon, tip) = if saved {
                (AppIcon::BookmarkFilled, "Remove from your collections")
            } else {
                (AppIcon::Bookmark, "Save")
            };
            el.child(action_lit(key, "save", icon, None, tip, p.lagoon, Act::Bookmark(Box::new(item.clone())), saved, p))
        })
        .when_some(watched, |el, on| {
            let (icon, tip) = if on { (AppIcon::EyeOn, "Stop watching") } else { (AppIcon::Eye, "Watch for new comments") };
            el.child(action_lit(key, "watch", icon, None, tip, p.amber, Act::Watch(Box::new(item.clone())), on, p))
        })
        .child(action(key, "copy", AppIcon::Copy, None, "Copy Hacker News link", p.amber, Act::Copy(web.clone()), p))
        .child(action(key, "web", AppIcon::Globe, None, "View on Hacker News", p.rose, Act::Open(web), p))
        .into_any_element()
}

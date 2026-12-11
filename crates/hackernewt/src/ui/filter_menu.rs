//! The Mute and Highlight entries of a post's right-click menu: mute or
//! highlight a story's site, mute its author, for good or for a week
//! (Mute for a week ▸); on a comment, mute the conversation it starts
//! (see `state::muted_chains`). Each confirms with a toast.

use gpui_kit::component::Icon;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::{Context, Window};
use hn_api::Item;

use crate::state::filters::{self, Kind, Which, expiry};
use crate::ui::icons::AppIcon;

fn entry(label: String, icon: AppIcon, which: Which, kind: Kind, value: String) -> PopupMenuItem {
    PopupMenuItem::new(label).icon(Icon::default().path(icon.path())).on_click(move |_, window, cx| {
        if let Some(said) = filters::add(which, kind, &value, cx) {
            window.push_notification(said, cx);
        }
    })
}

/// What a story's mutes act on: its site and its author.
fn targets(item: &Item) -> Vec<(Kind, String, String)> {
    let mut out = Vec::new();
    if let Some(site) = item.domain() {
        out.push((Kind::Site, site.to_string(), site.to_string()));
    }
    let author = item.author().to_string();
    if !author.is_empty() {
        out.push((Kind::Person, format!("@{author}"), author));
    }
    out
}

/// Add the entries for a story, or a comment's mute-the-conversation.
pub fn add(menu: PopupMenu, item: &Item, window: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
    if item.is_comment() {
        let id = item.id;
        let label = if crate::state::muted_chains::is_muted(id, cx) {
            "Unmute this conversation"
        } else {
            "Mute this conversation"
        };
        return menu.separator().item(PopupMenuItem::new(label).icon(Icon::default().path(AppIcon::Shield.path())).on_click(move |_, window, cx| {
            let said = crate::state::muted_chains::toggle(id, cx);
            window.push_notification(said, cx);
        }));
    }
    if item.title.is_none() {
        return menu;
    }
    let mut menu = menu.separator();
    let targets = targets(item);
    for (kind, shown, value) in &targets {
        menu = menu.item(entry(format!("Mute {shown}"), AppIcon::Shield, Which::Mute, *kind, value.clone()));
        if *kind == Kind::Site {
            menu = menu.item(entry(format!("Highlight {shown}"), AppIcon::Sparkles, Which::Highlight, *kind, value.clone()));
        }
    }
    if !targets.is_empty() {
        menu = menu.submenu_with_icon(Some(Icon::default().path(AppIcon::Clock.path())), "Mute for a week", window, cx, move |menu, _, _| {
            targets.iter().fold(menu, |menu, (kind, shown, value)| {
                let (kind, value) = (*kind, value.clone());
                menu.item(PopupMenuItem::new(shown.clone()).on_click(move |_, window, cx| {
                    if let Some(said) = expiry::add_for(kind, &value, expiry::WEEK, cx) {
                        window.push_notification(said, cx);
                    }
                }))
            })
        });
    }
    menu
}

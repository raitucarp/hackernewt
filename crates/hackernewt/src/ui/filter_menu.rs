//! The Mute and Highlight entries of a post's right-click menu: mute or
//! highlight a story's site, mute its author; on a comment, mute the
//! conversation it starts (see `state::muted_chains`). Each confirms with
//! a toast.

use gpui_kit::App;
use gpui_kit::component::Icon;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use hn_api::Item;

use crate::state::filters::{self, Kind, Which};
use crate::ui::icons::AppIcon;

fn entry(label: String, icon: AppIcon, which: Which, kind: Kind, value: String) -> PopupMenuItem {
    PopupMenuItem::new(label).icon(Icon::default().path(icon.path())).on_click(move |_, window, cx| {
        if let Some(said) = filters::add(which, kind, &value, cx) {
            window.push_notification(said, cx);
        }
    })
}

/// Add the entries for a story, or a comment's mute-the-conversation.
pub fn add(menu: PopupMenu, item: &Item, cx: &App) -> PopupMenu {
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
    if let Some(site) = item.domain() {
        menu = menu.item(entry(format!("Mute {site}"), AppIcon::Shield, Which::Mute, Kind::Site, site.to_string())).item(entry(
            format!("Highlight {site}"),
            AppIcon::Sparkles,
            Which::Highlight,
            Kind::Site,
            site.to_string(),
        ));
    }
    let author = item.author().to_string();
    if !author.is_empty() {
        menu = menu.item(entry(format!("Mute @{author}"), AppIcon::Shield, Which::Mute, Kind::Person, author));
    }
    menu
}

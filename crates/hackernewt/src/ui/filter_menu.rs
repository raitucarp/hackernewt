//! The Mute and Highlight entries of a story's right-click menu: mute or
//! highlight its site, mute its author. Each confirms with a toast.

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

/// Add the entries for a story; comments get none.
pub fn add(menu: PopupMenu, item: &Item) -> PopupMenu {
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

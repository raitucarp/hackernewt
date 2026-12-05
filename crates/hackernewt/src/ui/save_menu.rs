//! "Save to" in an item's right-click menu: every collection with a check
//! when the item is in it, and a way to start a new one.

use gpui_kit::component::Icon;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::{Context, Window};
use hn_api::Item;

use crate::state::collections;
use crate::ui::icons::AppIcon;
use crate::ui::name_prompt;

fn entries(menu: PopupMenu, item: &Item, cx: &Context<PopupMenu>) -> PopupMenu {
    let lib = collections::library(cx);
    let mut menu = menu;
    for c in &lib.collections {
        let (id, name, item) = (c.id.clone(), c.name.clone(), item.clone());
        let entry = PopupMenuItem::new(c.name.clone()).checked(lib.holds(&c.id, item.id)).on_click(move |_, window, cx| {
            let now_in = collections::toggle_in(&id, &item, cx);
            window.push_notification(if now_in { format!("Saved to {name}") } else { format!("Removed from {name}") }, cx);
        });
        menu = menu.item(entry);
    }
    let item = item.clone();
    menu.separator().item(PopupMenuItem::new("New collection…").icon(Icon::default().path(AppIcon::Plus.path())).on_click(move |_, window, cx| {
        let item = item.clone();
        name_prompt::open(
            "New collection",
            "",
            "Create",
            move |name, window, cx| {
                let id = collections::update(cx, |lib| lib.create(&name));
                collections::toggle_in(&id, &item, cx);
                window.push_notification(format!("Saved to {name}"), cx);
            },
            window,
            cx,
        );
    }))
}

pub fn add(menu: PopupMenu, item: &Item, window: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
    let item = item.clone();
    let icon = Icon::default().path(AppIcon::Bookmark.path());
    menu.separator().submenu_with_icon(Some(icon), "Save to", window, cx, move |menu, _, cx| entries(menu, &item, cx))
}

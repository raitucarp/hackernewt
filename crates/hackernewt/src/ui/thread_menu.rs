//! The thread entries of the item menu: At a glance and the links shared,
//! for a story with replies.

use gpui_kit::App;
use gpui_kit::component::Icon;
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use hn_api::Item;

use crate::ui::icons::AppIcon;

fn entry(label: impl Into<gpui_kit::SharedString>, icon: AppIcon, run: impl Fn(&mut gpui_kit::Window, &mut App) + 'static) -> PopupMenuItem {
    PopupMenuItem::new(label).icon(Icon::default().path(icon.path())).on_click(move |_, window, cx| run(window, cx))
}

pub fn add(mut menu: PopupMenu, item: &Item, _cx: &App) -> PopupMenu {
    let id = item.id;
    if item.parent.is_none() && !item.kids.is_empty() {
        menu = menu.item(entry("At a glance…", AppIcon::Chart, move |w, cx| super::thread_glance::open(id, w, cx))).item(entry(
            "Links in this thread…",
            AppIcon::Link,
            move |w, cx| super::thread_links::open(id, w, cx),
        ));
    }
    menu
}

//! "Save to" in an item's right-click menu: every collection with a check
//! when the item is in it, and a way to start a new one. A saved post also
//! gets "Tags…" and "Add note…" (or "Edit note…" and "Remove note"). Removing a post
//! or a note offers Undo.

use gpui_kit::component::Icon;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::{App, Context, Window};
use hn_api::{Item, ItemId};

use crate::state::collections;
use crate::ui::icons::AppIcon;
use crate::ui::name_prompt;

/// The bookmark button and `s`: save to "Saved", or take the post out of
/// every collection, with Undo.
pub fn bookmark(item: &Item, window: &mut Window, cx: &mut App) {
    if !collections::contains(item.id, cx) {
        collections::save(item, cx);
        window.push_notification("Saved", cx);
        return;
    }
    let taken = collections::take(item.id, cx);
    crate::ui::undo::offer("Removed from your collections", move |_, cx| collections::update(cx, |lib| lib.put_back(taken.clone())), window, cx);
}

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
    let id = item.id;
    let item = item.clone();
    let icon = Icon::default().path(AppIcon::Bookmark.path());
    let menu = menu.separator().submenu_with_icon(Some(icon), "Save to", window, cx, move |menu, _, cx| entries(menu, &item, cx));
    notes(menu, id, cx)
}

/// Ask for the note on saved post `id`, starting from the one it has.
pub fn edit_note(id: ItemId, window: &mut Window, cx: &mut App) {
    let note = collections::library(cx).note(id).unwrap_or_default().to_string();
    let done = move |text: String, window: &mut Window, cx: &mut App| {
        collections::update(cx, |lib| lib.set_note(id, &text));
        window.push_notification("Note saved", cx);
    };
    name_prompt::ask("Note", &note, "A line to remember it by", "Save note", done, window, cx);
}

/// Ask for the tags on saved post `id`, starting from the ones it has.
pub fn edit_tags(id: ItemId, window: &mut Window, cx: &mut App) {
    let tags = collections::library(cx).tags(id).join(", ");
    let done = move |text: String, _: &mut Window, cx: &mut App| collections::update(cx, |lib| lib.set_tags(id, collections::tags::parse(&text)));
    name_prompt::ask("Tags", &tags, "Tags, separated by commas", "Save tags", done, window, cx);
}

/// The note entries, for a saved post.
fn notes(menu: PopupMenu, id: ItemId, cx: &Context<PopupMenu>) -> PopupMenu {
    let lib = collections::library(cx);
    if !lib.contains(id) {
        return menu;
    }
    let has = lib.note(id).is_some();
    let menu = menu.item(PopupMenuItem::new("Tags…").icon(Icon::default().path(AppIcon::Tag.path())).on_click(move |_, window, cx| edit_tags(id, window, cx)));
    let icon = Icon::default().path(AppIcon::Quill.path());
    let menu = menu.item(PopupMenuItem::new(if has { "Edit note…" } else { "Add note…" }).icon(icon).on_click(move |_, window, cx| edit_note(id, window, cx)));
    if !has {
        return menu;
    }
    menu.item(PopupMenuItem::new("Remove note").on_click(move |_, window, cx| {
        let Some(old) = collections::library(cx).note(id).map(str::to_string) else { return };
        collections::update(cx, |lib| lib.set_note(id, ""));
        crate::ui::undo::offer("Note removed", move |_, cx| collections::update(cx, |lib| lib.set_note(id, &old)), window, cx);
    }))
}

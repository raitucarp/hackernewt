//! The bar above saved posts: a chip per collection with its count (right-
//! click one of yours to rename or delete it), Select (many at once),
//! "New collection", Export, Save as a book (one PDF of every story and its
//! comments), Save as an e-book (EPUB, see `ui::saved_epub`), and a button
//! that shows the collections file on disk.

use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, SharedString, Stateful, div, px};

use super::saved::SavedView;
use crate::state::collections::{self, SAVED};
use crate::theme::{Palette, gradient};
use crate::ui::icons::AppIcon;
use crate::ui::name_prompt;
use crate::ui::pill::{icon_pill, pill};
use crate::ui::reach::Reach as _;

fn chip(id: &str, label: String, count: usize, active: bool, p: &Palette) -> Stateful<Div> {
    div()
        .id(SharedString::from(format!("saved-chip-{id}")))
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(12.))
        .h(px(30.))
        .rounded_full()
        .text_sm()
        .cursor_pointer()
        .reach(label.clone(), p)
        .border_1()
        .map(|el| {
            if active {
                el.bg(gradient::with_alpha(p.ember, 0.12)).border_color(p.ember).text_color(p.text)
            } else {
                el.border_color(p.border).text_color(p.muted).hover(|el| el.bg(p.surface_hover))
            }
        })
        .child(label)
        .child(div().text_xs().text_color(p.subtle).child(count.to_string()))
}

pub fn bar(view: &SavedView, p: &Palette, cx: &mut Context<SavedView>) -> AnyElement {
    let find = super::saved_find::field(&view.query, p);
    let selecting = view.selecting;
    let lib = collections::library(cx);
    let filter = view.filter.clone().filter(|id| lib.get(id).is_some());
    let mut chips = vec![chip("all", "All".into(), lib.all().len(), filter.is_none(), p).on_click(cx.listener(|this, _, _, cx| this.show(None, cx))).into_any_element()];
    for c in &lib.collections {
        let (id, name) = (c.id.clone(), c.name.clone());
        let pick = id.clone();
        let el =
            chip(&c.id, c.name.clone(), c.items.len(), filter.as_deref() == Some(c.id.as_str()), p).on_click(cx.listener(move |this, _, _, cx| this.show(Some(pick.clone()), cx)));
        if id == SAVED {
            chips.push(el.into_any_element());
            continue;
        }
        let view = cx.weak_entity();
        chips.push(
            el.context_menu(move |menu, _, _| {
                let (rename_id, rename_name, delete_id, view) = (id.clone(), name.clone(), id.clone(), view.clone());
                menu.item(PopupMenuItem::new("Rename…").on_click(move |_, window, cx| {
                    let id = rename_id.clone();
                    name_prompt::open("Rename collection", &rename_name, "Rename", move |name, _, cx| collections::update(cx, |lib| lib.rename(&id, &name)), window, cx);
                }))
                .item(PopupMenuItem::new("Delete collection").on_click(move |_, window, cx| {
                    let Some(deleted) = collections::update(cx, |lib| lib.delete_keeping(&delete_id)) else { return };
                    let _ = view.update(cx, |this, cx| this.show(None, cx));
                    let message = match deleted.moved() {
                        0 => format!("Deleted “{}”. Its posts are still in your other collections", deleted.name()),
                        1 => format!("Deleted “{}”. 1 post only it held moved to Saved", deleted.name()),
                        n => format!("Deleted “{}”. {n} posts only it held moved to Saved", deleted.name()),
                    };
                    crate::ui::undo::offer(message, move |_, cx| collections::update(cx, |lib| lib.restore(deleted.clone())), window, cx);
                }))
            })
            .into_any_element(),
        );
    }
    let view = cx.weak_entity();
    let create = pill("saved-new", "New collection", AppIcon::Plus, false, p).on_click(move |_, window, cx| {
        let view = view.clone();
        name_prompt::open(
            "New collection",
            "",
            "Create",
            move |name, _, cx| {
                let id = collections::update(cx, |lib| lib.create(&name));
                let _ = view.update(cx, |this, cx| this.show(Some(id), cx));
            },
            window,
            cx,
        );
    });
    let shown = filter.clone();
    let export = icon_pill("saved-export", AppIcon::Download, "Export as Markdown (name the file .json for JSON, .csv for a spreadsheet)", p)
        .on_click(move |_, window, cx| super::saved_export::export(shown.clone(), window, cx));
    let (book_of, lib) = (filter.clone(), collections::library(cx));
    let (title, ids) = match book_of.as_deref().and_then(|id| lib.get(id)) {
        Some(c) => (c.name.clone(), c.items.iter().map(|b| b.id).collect::<Vec<_>>()),
        None => ("Saved".to_string(), lib.collections.iter().flat_map(|c| c.items.iter().map(|b| b.id)).collect()),
    };
    let (epub_title, epub_ids) = (title.clone(), ids.clone());
    let book = icon_pill("saved-book", AppIcon::News, "Save as a book: every story and its comments in one PDF", p)
        .on_click(move |_, window, cx| crate::ui::saved_book::save(title.clone(), ids.clone(), window, cx));
    let epub = icon_pill("saved-epub", AppIcon::Quill, "Save as an e-book (EPUB) for a reader app or device", p)
        .on_click(move |_, window, cx| crate::ui::saved_epub::save(epub_title.clone(), epub_ids.clone(), window, cx));
    let import =
        icon_pill("saved-import", AppIcon::Upload, "Import bookmarks from a Markdown, JSON or CSV file", p).on_click(|_, window, cx| super::saved_import::import(window, cx));
    let select = pill("saved-select", if selecting { "Done" } else { "Select" }, AppIcon::Check, selecting, p)
        .on_click(cx.listener(move |this, _, _, cx| this.set_selecting(!selecting, cx)));
    let reveal = icon_pill("saved-file", AppIcon::Folder, "Show the collections file", p).on_click(|_, _, cx| cx.reveal_path(&collections::file(cx)));
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.))
        .px(px(14.))
        .py(px(10.))
        .border_b_1()
        .border_color(p.hairline)
        .child(div().flex_1().min_w_0().flex().flex_wrap().gap(px(6.)).children(chips))
        .child(find)
        .child(select)
        .child(create)
        .child(import)
        .child(export)
        .child(book)
        .child(epub)
        .child(reveal)
        .into_any_element()
}

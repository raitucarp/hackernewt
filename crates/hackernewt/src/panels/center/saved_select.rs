//! Select mode on the Saved page: "Select" in the bar turns it on, and a
//! click on a card then picks it (an orange edge and a check) instead of
//! opening it. A strip under the bar counts the picked posts and moves,
//! tags or removes them together, each with Undo. "Done" leaves.

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, WeakEntity, Window, div, px, transparent_black};
use hn_api::ItemId;

use super::SavedView;
use crate::state::collections::{self, Library, tags};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::masonry::Tile;
use crate::ui::name_prompt;
use crate::ui::pill::pill;
use crate::ui::reach::Reach as _;
use crate::util::format::noun;

/// `tile` under a cover that picks it, or unpicks it.
pub(super) fn wrap(tile: Tile, id: ItemId, picked: bool, view: &WeakEntity<SavedView>, p: &Palette) -> Tile {
    let view = view.clone();
    let check = div()
        .absolute()
        .top(px(10.))
        .right(px(10.))
        .size(px(22.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(if picked { p.ember } else { p.border })
        .bg(if picked { p.ember } else { p.surface })
        .when(picked, |el| el.child(glyph(AppIcon::Check, 12., p.on_accent)));
    let cover = div()
        .id(SharedString::from(format!("saved-pick-{id}")))
        .absolute()
        .inset_0()
        .occlude()
        .rounded(px(16.))
        .border_2()
        .cursor_pointer()
        .border_color(if picked { p.ember } else { transparent_black() })
        .bg(if picked { gradient::with_alpha(p.ember, 0.08) } else { transparent_black() })
        .hover(|el| el.bg(gradient::with_alpha(p.ember, 0.05)))
        .reach(if picked { "Unpick this post" } else { "Pick this post" }, p)
        .on_click(move |_, _, cx| {
            let _ = view.update(cx, |this, cx| this.toggle_pick(id, cx));
        })
        .child(check);
    let element = div().relative().child(tile.element).child(cover).into_any_element();
    Tile { element, ..tile }
}

/// Change the library for the picked posts, say what changed, and offer
/// Undo, which puts the whole library back as it was.
fn change(view: &WeakEntity<SavedView>, said: String, window: &mut Window, cx: &mut App, f: impl FnOnce(&mut Library, &[ItemId])) {
    let Some(ids) = view.upgrade().map(|v| v.read(cx).picked.iter().copied().collect::<Vec<_>>()) else { return };
    let before = collections::library(cx).clone();
    collections::update(cx, |lib| f(lib, &ids));
    let _ = view.update(cx, |this, cx| this.set_selecting(false, cx));
    crate::ui::undo::offer(said, move |_, cx| collections::update(cx, |lib| *lib = before.clone()), window, cx);
}

fn posts(n: usize) -> String {
    format!("{n} {}", noun(n, "post", "posts"))
}

/// The strip of actions for the picked posts.
pub(super) fn strip(view: &SavedView, p: &Palette, cx: &mut Context<SavedView>) -> AnyElement {
    let n = view.picked.len();
    let shown: Vec<ItemId> = view.shown(cx).iter().map(|b| b.id).collect();
    let all = !shown.is_empty() && shown.iter().all(|id| view.picked.contains(id));
    let weak = cx.weak_entity();
    let everything = pill("saved-pick-all", if all { "Select none" } else { "Select all" }, AppIcon::Check, false, p).on_click(cx.listener(move |this, _, _, cx| {
        this.picked = if all { Default::default() } else { shown.iter().copied().collect() };
        cx.notify();
    }));
    let (from, lib) = (view.filter.clone(), collections::library(cx));
    let targets: Vec<(String, String)> = lib.collections.iter().filter(|c| from.as_deref() != Some(c.id.as_str())).map(|c| (c.id.clone(), c.name.clone())).collect();
    let mover = weak.clone();
    let move_to = Button::new("saved-move").label("Move to").icon(Icon::default().path(AppIcon::Folder.path())).outline().small().rounded_full().h(px(28.)).dropdown_menu(
        move |mut menu, _, _| {
            for (id, name) in targets.clone() {
                let (view, from) = (mover.clone(), from.clone());
                menu = menu.item(PopupMenuItem::new(name.clone()).on_click(move |_, window, cx| {
                    let to = id.clone();
                    change(&view, format!("Moved {} to {name}", posts(n)), window, cx, |lib, ids| {
                        lib.move_to(ids, from.as_deref(), &to);
                    });
                }));
            }
            menu
        },
    );
    let tagger = weak.clone();
    let tag = pill("saved-tag-picked", "Tag…", AppIcon::Tag, false, p).when(n > 0, |el| {
        el.on_click(move |_, window, cx| {
            let view = tagger.clone();
            let done = move |text: String, window: &mut Window, cx: &mut App| {
                let new = tags::parse(&text);
                if new.is_empty() {
                    return;
                }
                let said = format!("Tagged {} {}", posts(n), new.iter().map(|t| format!("#{t}")).collect::<Vec<_>>().join(" "));
                change(&view, said, window, cx, |lib, ids| ids.iter().for_each(|id| lib.add_tags(*id, &new)));
            };
            name_prompt::ask(format!("Tag {}", posts(n)), "", "Tags, separated by commas", "Add tags", done, window, cx);
        })
    });
    let remover = weak.clone();
    let remove = pill("saved-remove-picked", "Remove", AppIcon::Close, false, p).when(n > 0, |el| {
        el.on_click(move |_, window, cx| change(&remover, format!("Removed {} from your collections", posts(n)), window, cx, |lib, ids| ids.iter().for_each(|id| lib.forget(*id))))
    });
    let said = if n == 0 { "Click posts to pick them".to_string() } else { format!("{} picked", posts(n)) };
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.))
        .px(px(14.))
        .py(px(8.))
        .border_b_1()
        .border_color(p.hairline)
        .bg(gradient::with_alpha(p.ember, 0.05))
        .child(div().flex_1().text_sm().text_color(if n == 0 { p.muted } else { p.text }).child(said))
        .child(everything)
        .child(div().when(n == 0, |el| el.opacity(0.5)).child(move_to))
        .child(div().when(n == 0, |el| el.opacity(0.5)).child(tag))
        .child(div().when(n == 0, |el| el.opacity(0.5)).child(remove))
        .into_any_element()
}

//! The right-click menu from the keyboard: `m` (or Shift+F10) opens the
//! selected post's menu beside it, to walk with the arrow keys (→ opens a
//! group, Enter chooses, Esc closes). The selected card marks where it is
//! as it paints, so the menu opens over it.

use gpui_kit::Focusable as _;
use gpui_kit::component::menu::PopupMenu;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Bounds, DismissEvent, Entity, FocusHandle, Global, Pixels, Point, Subscription, Window, anchored, canvas, deferred, point, px};
use hn_api::{Item, ItemId};

/// Where the selected card was last painted.
#[derive(Default)]
struct Anchor(Option<(ItemId, Bounds<Pixels>)>);

impl Global for Anchor {}

struct KeyMenu {
    menu: Entity<PopupMenu>,
    at: Point<Pixels>,
    _closed: Subscription,
}

impl Global for KeyMenu {}

/// An invisible layer over the selected card that notes where it is.
pub fn mark(id: ItemId) -> impl IntoElement {
    canvas(move |bounds, _, cx: &mut App| cx.set_global(Anchor(Some((id, bounds)))), |_, _, _, _| {}).absolute().top_0().left_0().size_full()
}

/// Where the menu for `id` opens: over its card, else under the pointer.
fn place(id: ItemId, window: &Window, cx: &App) -> Point<Pixels> {
    match cx.try_global::<Anchor>().and_then(|a| a.0).filter(|(at, _)| *at == id) {
        Some((_, card)) => card.origin + point(px(56.), px(36.)),
        None => window.mouse_position(),
    }
}

/// Open `item`'s menu from the keyboard, with focus in it; focus goes
/// back to `back` when it closes.
pub fn open(item: Item, back: Option<FocusHandle>, window: &mut Window, cx: &mut App) {
    let at = place(item.id, window, cx);
    let menu = PopupMenu::build(window, cx, move |menu, window, cx| super::item_menu::for_item(menu, &item, window, cx));
    menu.read(cx).focus_handle(cx).focus(window, cx);
    let closed = window.subscribe(&menu, cx, move |_, _: &DismissEvent, window, cx| {
        if let Some(back) = &back {
            back.focus(window, cx);
        }
        cx.defer(|cx| {
            if cx.has_global::<KeyMenu>() {
                cx.remove_global::<KeyMenu>();
                cx.refresh_windows();
            }
        });
    });
    cx.set_global(KeyMenu { menu, at, _closed: closed });
    cx.refresh_windows();
}

/// The open menu, drawn over everything.
pub fn overlay(cx: &App) -> Option<AnyElement> {
    let open = cx.try_global::<KeyMenu>()?;
    let menu = anchored().position(open.at).snap_to_window_with_margin(px(8.)).child(open.menu.clone());
    Some(deferred(menu).with_priority(2).into_any_element())
}

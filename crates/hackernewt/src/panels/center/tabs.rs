//! The strip of thread tabs under the header (see `state::tabs`): click a
//! tab to switch, its x or a middle click to close. Ctrl+Tab and
//! Ctrl+Shift+Tab go through them, Ctrl+W closes the one on screen. A tab
//! you've left shows how many comments its thread got since, and
//! Ctrl+Shift+T reopens the one closed last. Right-click a tab to pin it
//! (it stays first, shows a pin and no ×), close it or close the others.

#[path = "thread_window.rs"]
pub(crate) mod thread_window;

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, menu::PopupMenu};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, KeyBinding, MouseButton, SharedString, actions, div, px};
use hn_api::ItemId;

use crate::state::{AppState, Route, tabs};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

actions!(tabs, [NextTab, PrevTab, CloseTab, ReopenTab]);

pub fn init(cx: &mut App) {
    let (close, reopen) = if cfg!(target_os = "macos") { ("cmd-w", "cmd-shift-t") } else { ("ctrl-w", "ctrl-shift-t") };
    cx.bind_keys([
        KeyBinding::new("ctrl-tab", NextTab, None),
        KeyBinding::new("ctrl-pagedown", NextTab, None),
        KeyBinding::new("ctrl-shift-tab", PrevTab, None),
        KeyBinding::new("ctrl-pageup", PrevTab, None),
        KeyBinding::new(close, CloseTab, None),
        KeyBinding::new(reopen, ReopenTab, None),
    ]);
    cx.on_action(|_: &NextTab, cx| tabs::cycle(1, cx));
    cx.on_action(|_: &PrevTab, cx| tabs::cycle(-1, cx));
    cx.on_action(|_: &CloseTab, cx| tabs::close_current(cx));
    cx.on_action(|_: &ReopenTab, cx| tabs::reopen(cx));
}

/// A thread's tab label: its title, or whose comment it is.
fn label(id: ItemId, cx: &App) -> SharedString {
    match AppState::items(cx).read(cx).get(id) {
        Some(item) => item.title.clone().unwrap_or_else(|| format!("Comment by {}", item.author())).into(),
        None => "Loading…".into(),
    }
}

/// The strip, once two threads or more are open or a tab can be reopened.
pub(super) fn strip(p: &Palette, cx: &App) -> Option<AnyElement> {
    let open = tabs::list(cx);
    // One thread needs no tabs; the strip comes with the second.
    let closed = tabs::closed(cx);
    if open.len() < 2 && closed == 0 {
        return None;
    }
    let shown = match AppState::nav(cx).read(cx).current() {
        Route::Item(id) => Some(*id),
        _ => None,
    };
    let tabs = open.into_iter().map(|id| tab(id, label(id, cx), (shown == Some(id), tabs::is_pinned(id, cx)), tabs::new_in(id, cx), p));
    Some(
        div()
            .id("thread-tabs")
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.))
            .px(px(10.))
            .py(px(6.))
            .border_b_1()
            .border_color(p.hairline)
            .h(px(41.))
            .overflow_x_scroll()
            .children(tabs)
            .when(closed > 0, |el| {
                let tip = if cfg!(target_os = "macos") {
                    "Reopen the tab you closed last (⌘⇧T)"
                } else {
                    "Reopen the tab you closed last (Ctrl+Shift+T)"
                };
                el.child(div().flex_1()).child(crate::ui::pill::icon_pill("tab-reopen", AppIcon::Resume, tip, p).on_click(|_, _, cx| tabs::reopen(cx)))
            })
            .into_any_element(),
    )
}

/// A tab's right-click menu.
fn menu(menu: PopupMenu, id: ItemId, pinned: bool) -> PopupMenu {
    let icon = |icon: AppIcon| Icon::default().path(icon.path());
    let menu = menu.item(PopupMenuItem::new(if pinned { "Unpin tab" } else { "Pin tab" }).icon(icon(AppIcon::Pin)).on_click(move |_, window, cx| {
        let said = tabs::toggle_pin(id, cx);
        window.push_notification(said, cx);
    }));
    let menu = if pinned {
        menu
    } else {
        menu.item(PopupMenuItem::new("Close tab").icon(icon(AppIcon::Close)).on_click(move |_, _, cx| tabs::close(id, cx)))
    };
    menu.item(PopupMenuItem::new("Close other tabs").on_click(move |_, _, cx| tabs::close_others(id, cx)))
}

fn tab(id: ItemId, title: SharedString, (active, pinned): (bool, bool), new: i64, p: &Palette) -> AnyElement {
    let group = SharedString::from(format!("tab-{id}"));
    let tip: SharedString = match new {
        0 => title.clone(),
        1 => format!("{title}\n1 new comment since you looked").into(),
        n => format!("{title}\n{n} new comments since you looked").into(),
    };
    div()
        .id(group.clone())
        .group(group.clone())
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .max_w(px(if pinned { 150. } else { 220. }))
        .h(px(28.))
        .pl(px(10.))
        .pr(px(if pinned { 10. } else { 4. }))
        .rounded(px(8.))
        .cursor_pointer()
        .reach(title.clone(), p)
        .text_xs()
        .map(|el| {
            if active {
                el.bg(gradient::accent_soft(p, 90., 0.16)).border_1().border_color(gradient::with_alpha(p.ember, 0.45)).text_color(p.text)
            } else {
                el.border_1().border_color(p.hairline).text_color(p.muted).hover(|el| el.bg(p.surface_hover).text_color(p.text))
            }
        })
        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
        .on_click(move |_, _, cx| tabs::show(id, cx))
        .on_mouse_down(MouseButton::Middle, move |_, _, cx| tabs::close(id, cx))
        .when(pinned, |el| el.child(glyph(AppIcon::Pin, 11., if active { p.ember } else { p.subtle })))
        .child(div().min_w_0().truncate().font_weight(if active { gpui_kit::FontWeight::SEMIBOLD } else { gpui_kit::FontWeight::NORMAL }).child(title))
        .when(new > 0 && !active, |el| {
            el.child(
                div()
                    .flex_none()
                    .px(px(6.))
                    .rounded_full()
                    .bg(gradient::with_alpha(p.ember, 0.18))
                    .text_color(p.ember)
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .child(format!("+{new}")),
            )
        })
        .when(!pinned, |el| {
            el.child(
                div()
                    .id(SharedString::from(format!("tab-close-{id}")))
                    .size(px(18.))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded(px(5.))
                    .when(!active, |el| el.invisible().group_hover(group, |el| el.visible()))
                    .hover(|el| el.bg(p.surface_hover))
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        tabs::close(id, cx);
                    })
                    .child(glyph(AppIcon::Close, 10., p.muted)),
            )
        })
        .context_menu(move |m, _, _| menu(m, id, pinned))
        .into_any_element()
}

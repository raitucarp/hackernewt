//! Split view: with it on, opening a story from a list (a feed, Rising,
//! Saved, History...) shows its thread beside the list instead of in its
//! place, so you can read one discussion after another without going back.
//! The keys keep moving through the list; Enter opens the next one beside.

use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, AnyView, App, KeyBinding, SharedString, actions, div, px};
use hn_api::ItemId;

use crate::state::{AppState, Route, prefs};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

actions!(split, [ToggleSplit]);

pub fn init(cx: &mut App) {
    cx.bind_keys([KeyBinding::new(if cfg!(target_os = "macos") { "cmd-\\" } else { "ctrl-\\" }, ToggleSplit, None)]);
    cx.on_action(|_: &ToggleSplit, cx| toggle(cx));
}

/// Turn split view on or off, and say which.
pub fn toggle(cx: &mut App) {
    prefs::update(cx, |p| p.split_view = !p.split_view);
    let on = prefs::get(cx).split_view;
    crate::ui::toast::show(if on { "Split view on: threads open beside the list".into() } else { "Split view off".into() }, None, cx);
}

/// Whether `root` is a page that lists stories to open.
fn lists(root: &Route) -> bool {
    matches!(
        root,
        Route::Feed(_)
            | Route::Rising
            | Route::Digest
            | Route::Custom(_)
            | Route::Saved(_)
            | Route::Watching
            | Route::History
            | Route::Following
            | Route::Inbox
            | Route::Domain(_)
            | Route::Past(_)
            | Route::Hiring
    )
}

/// The thread to show beside `root`'s list, when split view applies.
pub(super) fn beside(route: &Route, root: &Route, cx: &App) -> Option<ItemId> {
    match route {
        Route::Item(id) if prefs::get(cx).split_view && lists(root) => Some(*id),
        _ => None,
    }
}

/// Re-lay the page out when split view is turned on or off.
pub(super) fn watch(window: &mut gpui_kit::Window, cx: &mut gpui_kit::Context<super::CenterPanel>) -> gpui_kit::Subscription {
    let mut split = prefs::get(cx).split_view;
    cx.observe_global_in::<prefs::Prefs>(window, move |this, window, cx| {
        let now = prefs::get(cx).split_view;
        if std::mem::replace(&mut split, now) != now {
            this.sync(window, cx);
        }
    })
}

impl super::CenterPanel {
    /// With split view on and a thread opened from a list, the thread's
    /// page to show beside it; the list stays the main page.
    pub(super) fn split_for(&mut self, route: &Route, window: &mut gpui_kit::Window, cx: &mut gpui_kit::Context<Self>) -> Option<(ItemId, super::routes::Page)> {
        let root = AppState::nav(cx).read(cx).root().clone();
        let id = beside(route, &root, cx)?;
        let returning = AppState::nav(cx).read(cx).returning();
        Some((id, self.view_for(route.clone(), returning, window, cx)))
    }
}

/// The header's split button: lit while split view is on.
pub(super) fn button(p: &Palette, cx: &App) -> AnyElement {
    let on = prefs::get(cx).split_view;
    let keys = if cfg!(target_os = "macos") { "⌘ \\" } else { "Ctrl \\" };
    div()
        .id("center-split")
        .size(px(32.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .reach("Split view", p)
        .when(on, |el| el.bg(gradient::accent_soft(p, 90., 0.16)))
        .hover(|el| el.bg(p.surface_hover))
        .tooltip(move |window, cx| {
            Tooltip::new(if on {
                format!("Split view is on · {keys}")
            } else {
                format!("Open threads beside the list · {keys}")
            })
            .build(window, cx)
        })
        .on_click(|_, _, cx| toggle(cx))
        .child(glyph(AppIcon::Split, 16., if on { p.ember } else { p.muted }))
        .into_any_element()
}

/// The list and the thread side by side, the divider between them draggable.
pub(super) fn panes(list: AnyView, thread: AnyView, id: ItemId, p: &Palette, cx: &App) -> AnyElement {
    let title: SharedString = AppState::items(cx).read(cx).get(id).map(|i| i.title.clone().unwrap_or_else(|| format!("Comment by {}", i.author()))).unwrap_or_default().into();
    let bar = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.))
        .h(px(38.))
        .px(px(12.))
        .border_b_1()
        .border_color(p.hairline)
        .child(div().flex_1().min_w_0().truncate().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(title))
        .child(icon("split-full", AppIcon::Split, "Read it full width (turns split view off)", p).on_click(|_, _, cx| toggle(cx)))
        .child(icon("split-close", AppIcon::Close, "Close the thread", p).on_click(|_, _, cx| AppState::nav(cx).update(cx, |nav, cx| nav.back(cx))));
    let side = div().size_full().flex().flex_col().border_l_1().border_color(p.hairline).child(bar).child(div().flex_1().min_h_0().child(thread));
    h_resizable("center-panes")
        .child(resizable_panel().size(px(460.)).size_range(px(320.)..px(900.)).child(div().size_full().child(list)))
        .child(resizable_panel().size_range(px(360.)..px(4000.)).child(side))
        .into_any_element()
}

fn icon(id: &'static str, icon: AppIcon, tip: &'static str, p: &Palette) -> gpui_kit::Stateful<gpui_kit::Div> {
    div()
        .id(id)
        .size(px(26.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.))
        .cursor_pointer()
        .reach(tip, p)
        .hover(|el| el.bg(p.surface_hover))
        .tooltip(move |window, cx| Tooltip::new(tip).build(window, cx))
        .child(glyph(icon, 13., p.muted))
}

//! Putting the demo's choices on screen.

use gpui_kit::{App, Context, Entity, Window};

use super::{Demo, Open};
use crate::panels::titlebar::AppTitleBar;
use crate::state::{AppState, collections, follows, inbox, settings_tab};
use crate::ui::json_view;
use crate::workspace::Workspace;

/// App-wide steps, once state and themes are ready: theme, bookmarks, the
/// watched user and where to open. Keeps `demo` as a global.
pub fn apply(demo: Demo, cx: &mut App) {
    if let Some(theme) = &demo.theme {
        crate::theme::select(theme, cx);
    }
    for item in &demo.saved {
        collections::toggle_bookmark(item, cx);
    }
    follows::set_demo_new(demo.following_new, cx);
    // Oldest first, so the first name in the fixture ends up on top.
    for name in demo.following.iter().rev() {
        follows::toggle(name, cx);
    }
    if let Some(name) = &demo.inbox {
        inbox::set_name(name, cx);
    }
    match demo.open.clone() {
        Some(Open::Route(route)) => AppState::go(route, cx),
        Some(Open::Settings(tab)) => settings_tab::open(tab, cx),
        None => {}
    }
    cx.set_global(demo);
}

/// Steps that need the window: the search box and the JSON viewer.
pub fn in_window(title_bar: &Entity<AppTitleBar>, window: &mut Window, cx: &mut Context<Workspace>) {
    let Some(demo) = super::get(cx).cloned() else { return };
    let title_bar = title_bar.clone();
    cx.defer_in(window, move |_, window, cx| {
        if let Some(text) = &demo.search {
            title_bar.update(cx, |bar, cx| bar.search_for(text, window, cx));
        }
        if let (Some(id), Some(json)) = (demo.json, demo.json_text.clone()) {
            json_view::open(format!("Item {id}"), json, window, cx);
        }
    });
}

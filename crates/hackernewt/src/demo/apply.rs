//! Putting the demo's choices on screen.

use gpui_kit::{App, AppContext as _, Context, Entity, Window};

use super::{Demo, Open};
use crate::panels::palette::CommandPalette;
use crate::panels::titlebar::AppTitleBar;
use crate::state::{AppState, collections, follows, inbox, settings_tab, watching};
use crate::ui::json_view;
use crate::workspace::Workspace;

/// App-wide steps, once state and themes are ready: theme, bookmarks, the
/// watched user and where to open. Keeps `demo` as a global.
pub fn apply(demo: Demo, cx: &mut App) {
    if let Some(theme) = &demo.theme {
        crate::theme::select(theme, cx);
    }
    let store = AppState::hub(cx).store().clone();
    for (id, samples) in &demo.trends {
        if let Err(err) = store.put_history(*id, samples) {
            log::warn!("demo score history for {id}: {err}");
        }
    }
    crate::state::filters::set_demo(&demo.filters, cx);
    crate::state::recent_searches::set_demo(&demo.recent_searches, cx);
    crate::state::rising::check(cx);
    for item in &demo.saved {
        collections::save(item, cx);
    }
    collections::update(cx, |lib| demo.notes.iter().for_each(|(id, note)| lib.set_note(*id, note)));
    collections::set_demo(&demo.extra, cx);
    follows::set_demo_new(demo.following_new, cx);
    // Oldest first, so the first name in the fixture ends up on top.
    for name in demo.following.iter().rev() {
        follows::toggle(name, cx);
    }
    watching::set_demo(&demo.watching, cx);
    crate::state::reading::set_demo(&demo.visited, cx);
    // Their threads in the cache, as if read, so History can search them.
    for (id, _) in &demo.visited {
        cx.background_spawn(AppState::hub(cx).load_thread(*id)).detach();
    }
    crate::state::resume::set_demo(&demo.extra, cx);
    crate::state::karma::set_demo(&demo.extra, cx);
    crate::state::person_notes::set_demo(&demo.extra, cx);
    crate::state::day_notes::set_demo(&demo.extra, cx);
    crate::state::flags::set_demo(&demo.extra, cx);
    crate::state::recent_tags::set_demo(&demo.extra, cx);
    crate::state::read_later::set_demo(&demo.extra, cx);
    crate::state::custom_feeds::set_demo(&demo.extra, cx);
    crate::state::followups::set_demo(&demo.extra, cx);
    crate::state::reminders::set_demo(&demo.extra, cx);
    crate::state::word_alerts::set_demo(&demo.extra, cx);
    super::live_tabs::start(cx);
    crate::state::morning::set_demo(&demo.extra, cx);
    crate::state::morning_book::set_demo(&demo.extra, cx);
    crate::state::highlights::set_demo(&demo.extra, cx);
    crate::state::muted_chains::set_demo(&demo.extra, cx);
    crate::state::front_page::set_demo(&demo.extra, cx);
    crate::state::pinned::set_demo(&demo.extra, cx);
    crate::ui::menu_recent::set_demo(&demo.extra, cx);
    crate::state::copy_formats::set_demo(&demo.extra, cx);
    crate::state::reading_goal::set_demo(&demo.extra, cx);
    crate::state::read_by::set_demo(&demo.extra, cx);
    crate::theme::accent::set_demo(&demo.extra, cx);
    crate::keys_custom::set_demo(&demo.extra, cx);
    crate::state::edits::set_demo(&demo.extra, cx);
    crate::state::retitled::set_demo(&demo.extra, cx);
    crate::state::fold_words::set_demo(&demo.extra, cx);
    crate::state::fold_here::set_demo(&demo.extra, cx);
    crate::state::activity::set_demo(&demo.extra, cx);
    crate::state::filters::expiry::set_demo(&demo.extra, cx);
    crate::state::snooze::set_demo(&demo.extra, cx);
    crate::state::thread_quiet::set_demo(&demo.extra, cx);
    crate::state::saved_searches::set_demo(&demo.extra, cx);
    crate::state::caught_up::set_demo(&demo.extra, cx);
    crate::state::reading_year::set_demo(&demo.extra, cx);
    crate::state::catch_up_alert::set_demo(&demo.extra, cx);
    crate::state::ebook_folder::set_demo(&demo.extra, cx);
    crate::state::site_time::set_demo(&demo.extra, cx);
    crate::state::site_passes::set_demo(&demo.extra, cx);
    crate::state::folder_sync::set_demo(&demo.extra, cx);
    crate::state::drafts::set_demo(&demo.extra, cx);
    crate::state::account::accounts::set_demo(&demo.extra, cx);
    if let Some(name) = &demo.signed_in {
        crate::state::account::set_demo_user(name, cx);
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

/// Steps that need the window: the search box, the palette and the JSON viewer.
pub fn in_window(title_bar: &Entity<AppTitleBar>, palette: &Entity<CommandPalette>, window: &mut Window, cx: &mut Context<Workspace>) {
    let Some(demo) = super::get(cx).cloned() else { return };
    let (title_bar, palette) = (title_bar.clone(), palette.clone());
    cx.defer_in(window, move |_, window, cx| {
        if let Some(text) = &demo.palette {
            palette.update(cx, |palette, cx| palette.show(text, window, cx));
        }
        if let Some(text) = &demo.search {
            title_bar.update(cx, |bar, cx| bar.search_for(text, window, cx));
        }
        if let (Some(id), Some(json)) = (demo.json, demo.json_text.clone()) {
            json_view::open(format!("Item {id}"), json, window, cx);
        }
    });
}

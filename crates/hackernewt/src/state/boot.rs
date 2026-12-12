//! Starting the shared state: the stores, then every feature's state in
//! the order they lean on each other.

use gpui_kit::{App, AppContext as _};
use hn_sync::Hub;

use super::*;

pub fn init(hub: Hub, cx: &mut App) {
    let items = cx.new(|_| ItemStore::default());
    let users = cx.new(|_| UserStore::default());
    let previews = cx.new(|_| PreviewStore::default());
    let nav = cx.new(|_| Navigator::default());
    let live = cx.new(|cx| LiveHub::new(&hub, items.clone(), users.clone(), cx));
    cx.set_global(AppState { hub, items, users, previews, nav, live });
    prefs::init(cx);
    flags::init(cx);
    update::init(cx);
    reading::init(cx);
    // Before collections, whose tidying keeps the downloaded articles.
    morning::init(cx);
    collections::init(cx);
    account::init(cx);
    inbox::init(cx);
    follows::init(cx);
    rising::init(cx);
    digest::init(cx);
    custom_feeds::init(cx);
    followups::init(cx);
    reminders::init(cx);
    word_alerts::init(cx);
    fold_words::init(cx);
    fold_here::init(cx);
    feed_rss::init(cx);
    edits::init(cx);
    retitled::init(cx);
    folder_sync::init(cx);
    ebook_folder::init(cx);
    watching::init(cx);
    filters::init(cx);
    search_alerts::init(cx);
    saved_searches::init(cx);
    quiet::init(cx);
    resume::init(cx);
    drafts::init(cx);
    karma::init(cx);
    person_notes::init(cx);
    day_notes::init(cx);
    highlights::init(cx);
    recent_tags::init(cx);
    highlights_folder::init(cx);
    muted_chains::init(cx);
    weekly::init(cx);
    pinned::init(cx);
    tabs::init(cx);
    snooze::init(cx);
    thread_quiet::init(cx);
    crate::ui::menu_recent::init(cx);
    copy_formats::init(cx);
    reading_goal::init(cx);
    read_by::init(cx);
    site_time::init(cx);
    site_passes::init(cx);
    caught_up::init(cx);
    timed_alerts::init(cx);
}

//! Shared application state: one global holding the sync hub and the
//! entity stores every view reads from.

pub mod account;
pub mod activity;
pub mod article_search;
pub mod articles;
pub mod batch;
pub mod catch_up;
pub mod catch_up_alert;
pub mod caught_up;
pub mod collections;
pub mod comment_media;
pub mod copy_formats;
pub mod custom_feeds;
pub mod digest;
pub mod discussed;
pub mod drafts;
pub mod ebook_folder;
pub mod edits;
pub mod feed_rss;
pub mod filters;
pub mod find_word;
pub mod focus_mode;
pub mod fold_here;
pub mod fold_words;
pub mod folder_sync;
pub mod follows;
pub mod followups;
pub mod for_a_while;
pub mod front_page;
mod held;
pub mod highlights;
pub mod highlights_folder;
pub mod hiring;
pub mod inbox;
mod items;
pub mod karma;
pub mod later_paste;
pub mod later_stats;
pub mod latest;
pub mod left_rows;
pub mod listen;
mod live;
pub mod morning;
pub mod muted_chains;
mod nav;
pub mod people;
pub mod person_notes;
pub mod pinned;
pub mod prefs;
mod previews;
pub mod progress;
pub mod quiet;
pub mod read_by;
pub mod read_by_alert;
pub mod read_later;
pub mod reading;
pub mod reading_goal;
pub mod reading_stats;
pub mod reading_time;
mod reading_width;
pub mod reading_year;
pub mod recent_searches;
pub mod related;
pub mod reminders;
pub mod resume;
pub mod retitled;
pub mod revisit;
pub mod revisit_digest;
pub mod rising;
pub mod saved_searches;
pub mod search_alerts;
pub mod settings_tab;
pub mod site_time;
pub mod snooze;
pub mod submit;
pub mod surprise;
pub mod tabs;
pub mod update;
mod users;
pub mod watching;
pub mod weekly;
pub mod were_here;
pub mod what_changed;
pub mod word_alerts;

pub use held::Held;
pub use items::ItemStore;
pub use live::{LiveEvent, LiveHub};
pub use nav::{Navigator, Route};
pub use previews::PreviewStore;
pub use users::UserStore;

use gpui_kit::{App, AppContext as _, Entity, Global};
use hn_sync::Hub;

pub struct AppState {
    pub hub: Hub,
    pub items: Entity<ItemStore>,
    pub users: Entity<UserStore>,
    pub previews: Entity<PreviewStore>,
    pub nav: Entity<Navigator>,
    pub live: Entity<LiveHub>,
}

impl Global for AppState {}

pub fn init(hub: Hub, cx: &mut App) {
    let items = cx.new(|_| ItemStore::default());
    let users = cx.new(|_| UserStore::default());
    let previews = cx.new(|_| PreviewStore::default());
    let nav = cx.new(|_| Navigator::default());
    let live = cx.new(|cx| LiveHub::new(&hub, items.clone(), users.clone(), cx));
    cx.set_global(AppState { hub, items, users, previews, nav, live });
    prefs::init(cx);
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
    highlights::init(cx);
    highlights_folder::init(cx);
    muted_chains::init(cx);
    weekly::init(cx);
    pinned::init(cx);
    tabs::init(cx);
    snooze::init(cx);
    crate::ui::menu_recent::init(cx);
    copy_formats::init(cx);
    reading_goal::init(cx);
    read_by::init(cx);
    site_time::init(cx);
    caught_up::init(cx);
    read_by_alert::init(cx);
    catch_up_alert::init(cx);
    revisit_digest::init(cx);
    progress::init(cx);
}

impl AppState {
    pub fn get(cx: &App) -> &AppState {
        cx.global::<AppState>()
    }

    pub fn hub(cx: &App) -> &Hub {
        &Self::get(cx).hub
    }

    pub fn items(cx: &App) -> Entity<ItemStore> {
        Self::get(cx).items.clone()
    }

    pub fn users(cx: &App) -> Entity<UserStore> {
        Self::get(cx).users.clone()
    }

    pub fn previews(cx: &App) -> Entity<PreviewStore> {
        Self::get(cx).previews.clone()
    }

    pub fn nav(cx: &App) -> Entity<Navigator> {
        Self::get(cx).nav.clone()
    }

    pub fn live(cx: &App) -> Entity<LiveHub> {
        Self::get(cx).live.clone()
    }

    /// Navigate from any click handler.
    pub fn go(route: Route, cx: &mut App) {
        Self::nav(cx).update(cx, |nav, cx| nav.push(route, cx));
    }
}

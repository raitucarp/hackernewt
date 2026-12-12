//! The morning e-book: when the morning download finishes and an
//! e-reader folder is set (see `ebook_folder`), the Read later stories you
//! haven't opened go into one EPUB there, "Read later, Dec 12", each with
//! its whole thread, ready on the e-reader with no Save dialog. Off until
//! turned on under Data & sync; kept in the cache's settings.

use std::path::PathBuf;

use gpui_kit::{App, Global};
use hn_api::{Item, ItemId};
use hn_cache::CacheStore;

use super::{AppState, ItemStore, ebook_folder, read_later};
use crate::util::format::noun;

const KEY: &str = "morning_book";
/// The most items read from a thread for the book.
const THREAD_LIMIT: usize = 2_000;

struct On(bool);

impl Global for On {}

pub fn init(cx: &mut App) {
    let on = AppState::hub(cx).store().setting(KEY).unwrap_or(false);
    cx.set_global(On(on));
}

/// Whether the morning download also makes the e-book.
pub fn on(cx: &App) -> bool {
    cx.try_global::<On>().is_some_and(|o| o.0)
}

pub fn set_on(on: bool, cx: &mut App) {
    cx.set_global(On(on));
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(KEY, &on)
    {
        log::warn!("could not save the morning e-book switch: {err}");
    }
    cx.refresh_windows();
}

/// Demo mode: `"morning_book": true`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    if let Some(on) = app.get("morning_book").and_then(serde_json::Value::as_bool) {
        cx.set_global(On(on));
    }
}

/// The morning download is done: make today's book, if it's wanted and
/// there's something unread and a folder to put it in.
pub fn make(cx: &mut App) {
    let Some(folder) = ebook_folder::get(cx).filter(|_| on(cx) && crate::demo::get(cx).is_none()) else { return };
    let ids = read_later::unread(cx);
    if ids.is_empty() {
        return;
    }
    let hub = AppState::hub(cx).clone();
    let title = format!("Read later, {}", jiff::ZonedDateTime::now().strftime("%b %-d"));
    cx.spawn(async move |cx| {
        for id in &ids {
            hub.load_thread(*id).await;
        }
        let store = hub.store().clone();
        let made = cx.background_executor().spawn(async move { write(&store, &ids, &title, folder) }).await;
        let said = match made {
            Ok((name, n)) => format!("Put {n} unread {} from Read later in {name}, in your e-book folder", noun(n, "story", "stories")),
            Err(err) => format!("Could not make the morning e-book: {err}"),
        };
        cx.update(|cx| crate::ui::toast::show(said, None, cx));
    })
    .detach();
}

/// Build the book from the cache and write it; its file name and stories.
fn write(store: &CacheStore, ids: &[ItemId], title: &str, folder: PathBuf) -> std::io::Result<(String, usize)> {
    let items = ItemStore::of(thread_items(store, ids));
    let (day, modified) = (crate::util::time::day(hn_cache::now()), jiff::Timestamp::now().strftime("%Y-%m-%dT%H:%M:%SZ").to_string());
    let book = crate::ui::saved_epub::epub(&items, ids, title, &day, &modified);
    let name = ebook_folder::file_name(title);
    std::fs::create_dir_all(&folder)?;
    std::fs::write(folder.join(&name), book.bytes)?;
    Ok((name, book.stories))
}

/// The cached items of each thread under `roots`, level by level.
fn thread_items(store: &CacheStore, roots: &[ItemId]) -> Vec<Item> {
    let mut all = Vec::new();
    for root in roots {
        let (mut level, mut read) = (vec![*root], 0);
        while !level.is_empty() && read < THREAD_LIMIT {
            let items = store.items(&level);
            read += items.len();
            level = items.iter().filter(|i| !i.deleted && !i.dead).flat_map(|i| i.kids.iter().copied()).collect();
            all.extend(items);
        }
    }
    all
}

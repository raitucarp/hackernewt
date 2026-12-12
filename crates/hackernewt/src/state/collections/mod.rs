//! Bookmarks and collections, saved as `collections.json` in the app's data
//! folder (see `hn_cache::AppPaths`). Every change rewrites the file at once;
//! a file that cannot be read is set aside as `collections.json.bad` rather
//! than overwritten.

mod bulk;
pub mod csv;
pub mod export;
pub mod import;
mod model;
mod offline;
mod order;
pub mod tags;
mod undo;

use std::path::{Path, PathBuf};

use gpui_kit::{App, BorrowAppContext as _, Global};
use hn_api::{Item, ItemId};
pub use model::{Bookmark, Library, SAVED};
pub use order::Place;
pub use undo::Taken;

use super::AppState;

const FILE: &str = "collections.json";

pub struct Collections {
    library: Library,
    path: PathBuf,
}

impl Global for Collections {}

fn load(path: &Path) -> Library {
    let Ok(text) = std::fs::read_to_string(path) else { return Library::default() };
    match serde_json::from_str::<Library>(&text) {
        Ok(lib) => lib.repaired(),
        Err(err) => {
            log::warn!("{} is not a collections file ({err}); keeping it as .bad", path.display());
            let _ = std::fs::rename(path, path.with_extension("json.bad"));
            Library::default()
        }
    }
}

fn store(path: &Path, library: &Library) {
    let write = || -> std::io::Result<()> {
        let json = serde_json::to_string_pretty(library).map_err(std::io::Error::other)?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, path)
    };
    if let Err(err) = write() {
        log::warn!("could not save {}: {err}", path.display());
    }
}

pub fn init(cx: &mut App) {
    let path = AppState::hub(cx).paths().data.join(FILE);
    let library = load(&path);
    cx.set_global(Collections { library, path });
    offline::record(cx);
}

pub fn library(cx: &App) -> &Library {
    &cx.global::<Collections>().library
}

/// Where the collections live on disk (written first if not yet saved).
pub fn file(cx: &App) -> PathBuf {
    let state = cx.global::<Collections>();
    if !state.path.exists() {
        store(&state.path, &state.library);
    }
    state.path.clone()
}

/// Change the library, write it out and repaint (bookmark icons follow).
/// The cache is told what is saved now (see [`offline`]).
pub fn update<R>(cx: &mut App, f: impl FnOnce(&mut Library) -> R) -> R {
    let out = cx.update_global::<Collections, _>(|state, _| {
        let out = f(&mut state.library);
        store(&state.path, &state.library);
        out
    });
    offline::record(cx);
    cx.refresh_windows();
    out
}

pub fn contains(id: ItemId, cx: &App) -> bool {
    cx.try_global::<Collections>().is_some_and(|c| c.library.contains(id))
}

/// Save `item` to "Saved" (and keep it for reading offline).
pub fn save(item: &Item, cx: &mut App) {
    if !contains(item.id, cx) {
        let mark = Bookmark::of(item, hn_cache::now());
        update(cx, |lib| lib.toggle(SAVED, mark));
        offline::keep(item, cx);
    }
}

/// Take `item` out of every collection; what comes back undoes it.
pub fn take(id: ItemId, cx: &mut App) -> Taken {
    update(cx, |lib| lib.take(id))
}

/// The demo's tags: `"app": { "tags": { "id": ["tag", …] } }`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(tags) = app.get("tags").and_then(|t| serde_json::from_value::<std::collections::BTreeMap<ItemId, Vec<String>>>(t.clone()).ok()) else { return };
    update(cx, |lib| tags.into_iter().for_each(|(id, tags)| lib.set_tags(id, tags)));
}

/// Add to or take out of one collection; `true` when it is now in.
pub fn toggle_in(collection: &str, item: &Item, cx: &mut App) -> bool {
    let mark = Bookmark::of(item, hn_cache::now());
    let now_in = update(cx, |lib| lib.toggle(collection, mark));
    if now_in {
        offline::keep(item, cx);
    }
    now_in
}

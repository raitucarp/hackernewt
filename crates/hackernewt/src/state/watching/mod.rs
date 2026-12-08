//! Stories you watch, saved as `watching.json` in the app's data folder.
//! Watching is HackerNewt's own: it keeps a watched story fresh, counts
//! the comments you haven't read on the Watching page and its row, and
//! notifies you about new ones. Opening the story marks them read. A file
//! that cannot be read is set aside as `watching.json.bad`.

pub mod alerts;
mod list;
mod poll;

use std::path::{Path, PathBuf};

use gpui_kit::{App, BorrowAppContext as _, Global};
use hn_api::{Item, ItemId, ItemKind};
pub use list::List;

use super::AppState;

const FILE: &str = "watching.json";

pub struct Watching {
    list: List,
    path: PathBuf,
    /// Watched stories with comments you haven't read, as last counted.
    fresh: usize,
}

impl Global for Watching {}

fn load(path: &Path) -> List {
    let Ok(text) = std::fs::read_to_string(path) else { return List::default() };
    serde_json::from_str(&text).unwrap_or_else(|err| {
        log::warn!("{} is not a watching file ({err}); keeping it as .bad", path.display());
        let _ = std::fs::rename(path, path.with_extension("json.bad"));
        List::default()
    })
}

fn save(path: &Path, list: &List) {
    let write = || -> std::io::Result<()> {
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(list).map_err(std::io::Error::other)?)?;
        std::fs::rename(&tmp, path)
    };
    if let Err(err) = write() {
        log::warn!("could not save {}: {err}", path.display());
    }
}

pub fn init(cx: &mut App) {
    let path = AppState::hub(cx).paths().data.join(FILE);
    let list = load(&path);
    cx.set_global(Watching { list, path, fresh: 0 });
    poll::init(cx);
}

pub fn list(cx: &App) -> &List {
    &cx.global::<Watching>().list
}

/// Stories and polls can be watched; comments and jobs can't.
pub fn can_watch(item: &Item) -> bool {
    matches!(item.kind, ItemKind::Story | ItemKind::Poll)
}

pub fn watching(id: ItemId, cx: &App) -> bool {
    cx.try_global::<Watching>().is_some_and(|w| w.list.contains(id))
}

/// Change the list with `f` and save it if `f` says it changed.
fn change(cx: &mut App, f: impl FnOnce(&mut List) -> bool) -> bool {
    cx.update_global::<Watching, _>(|state, _| {
        let changed = f(&mut state.list);
        if changed {
            save(&state.path, &state.list);
        }
        changed
    })
}

/// Watch `story` or stop, save, and repaint. Returns the message to show.
pub fn toggle(story: &Item, cx: &mut App) -> String {
    let mut on = false;
    change(cx, |list| {
        on = list.toggle(story.id, story.descendants, hn_cache::now());
        true
    });
    poll::fetch(cx);
    recount(cx);
    cx.refresh_windows();
    let title = story.title.as_deref().unwrap_or("the story");
    if on {
        format!("Watching “{title}”. New comments show on the Watching page.")
    } else {
        format!("Stopped watching “{title}”")
    }
}

/// You opened `story`: its comments so far are read.
pub fn opened(story: &Item, cx: &mut App) {
    if cx.has_global::<Watching>() && change(cx, |list| list.saw(story.id, story.descendants)) {
        recount(cx);
    }
}

/// Comments on watched story `id` you haven't read.
pub fn unseen(id: ItemId, cx: &App) -> i64 {
    let comments = AppState::items(cx).read(cx).get(id).map_or(0, |item| item.descendants);
    cx.try_global::<Watching>().map_or(0, |w| w.list.unseen(id, comments))
}

/// How many watched stories have comments you haven't read.
pub fn fresh_count(cx: &App) -> usize {
    cx.try_global::<Watching>().map_or(0, |w| w.fresh)
}

/// Count stories with unread comments again; repaint if that changed.
fn recount(cx: &mut App) {
    let count = list(cx).ids().into_iter().filter(|id| unseen(*id, cx) > 0).count();
    let changed = cx.update_global::<Watching, _>(|state, _| std::mem::replace(&mut state.fresh, count) != count);
    if changed {
        cx.refresh_windows();
    }
}

/// Demo mode: watch `stories`, each with its last `n` comments unread.
pub fn set_demo(stories: &[(Item, i64)], cx: &mut App) {
    let now = hn_cache::now();
    change(cx, |list| {
        for (story, n) in stories.iter().rev() {
            list.toggle(story.id, story.descendants, now);
            list.saw(story.id, story.descendants - n);
        }
        true
    });
    poll::fetch(cx);
}

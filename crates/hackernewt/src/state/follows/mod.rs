//! People you follow, saved as `follows.json` in the app's data folder.
//! Following is HackerNewt's own (HN has no follow): it lists their posts
//! on the Following page, counts the ones you haven't seen, notifies you
//! about new ones and gives Profile Updates a filter. Every change rewrites
//! the file at once; one that cannot be read is set aside as
//! `follows.json.bad` rather than overwritten.

pub mod alerts;
mod list;
mod watch;

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use gpui_kit::{App, BorrowAppContext as _, Global};
use hn_api::ItemId;
pub use list::List;

use super::AppState;

const FILE: &str = "follows.json";

struct Follows {
    list: List,
    path: PathBuf,
    /// Posts of people you follow that you haven't seen, as last counted.
    unseen: usize,
    /// How many of each person's newest posts start out as new (demo only).
    skip: usize,
}

impl Global for Follows {}

fn load(path: &Path) -> List {
    let Ok(text) = std::fs::read_to_string(path) else { return List::default() };
    serde_json::from_str(&text).unwrap_or_else(|err| {
        log::warn!("{} is not a follows file ({err}); keeping it as .bad", path.display());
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
    cx.set_global(Follows { list, path, unseen: 0, skip: 0 });
    watch::init(cx);
}

pub fn list(cx: &App) -> &List {
    &cx.global::<Follows>().list
}

pub fn follows(name: &str, cx: &App) -> bool {
    cx.try_global::<Follows>().is_some_and(|f| f.list.contains(name))
}

/// Change the list with `f` and save it if `f` says it changed.
fn change(cx: &mut App, f: impl FnOnce(&mut List) -> bool) {
    cx.update_global::<Follows, _>(|state, _| {
        if f(&mut state.list) {
            save(&state.path, &state.list);
        }
    });
}

/// Follow `name` or stop following, save, and repaint every Follow button.
/// Returns the message to show.
pub fn toggle(name: &str, cx: &mut App) -> String {
    let now = hn_cache::now();
    let mut followed = false;
    change(cx, |list| {
        followed = list.toggle(name, now);
        true
    });
    if followed {
        AppState::users(cx).update(cx, |users, cx| users.ensure_user(name, cx));
    }
    watch::recount(cx);
    cx.refresh_windows();
    if followed {
        format!("Following {name}. Their posts are on the Following page.")
    } else {
        format!("Stopped following {name}")
    }
}

/// How many posts of people you follow you haven't seen yet.
pub fn unseen_count(cx: &App) -> usize {
    cx.try_global::<Follows>().map_or(0, |f| f.unseen)
}

/// The posts of people you follow that you haven't seen yet.
pub fn unseen(cx: &App) -> HashSet<ItemId> {
    let users = AppState::users(cx).read(cx);
    let list = list(cx);
    list.people.iter().filter_map(|f| users.user(&f.name).map(|user| list.unseen(&f.name, &user.submitted))).flatten().collect()
}

/// You've seen everything posted so far: the count goes back to zero.
pub fn mark_all_seen(cx: &mut App) {
    let users = AppState::users(cx).read(cx);
    let newest: Vec<(String, ItemId)> = list(cx).people.iter().filter_map(|f| Some((f.name.clone(), users.user(&f.name)?.submitted.iter().copied().max()?))).collect();
    change(cx, |list| newest.iter().fold(false, |changed, (name, id)| list.mark_seen(name, *id) | changed));
    watch::recount(cx);
}

/// Demo mode: leave each person's `n` newest posts counted as new.
pub fn set_demo_new(n: usize, cx: &mut App) {
    cx.update_global::<Follows, _>(|state, _| state.skip = n);
}

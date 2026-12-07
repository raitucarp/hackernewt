//! People you follow, saved as `follows.json` in the app's data folder.
//! Following is HackerNewt's own (HN has no follow): it lists their posts
//! on the Following page and gives Profile Updates a filter. Every change
//! rewrites the file at once; one that cannot be read is set aside as
//! `follows.json.bad` rather than overwritten.

use std::path::{Path, PathBuf};

use gpui_kit::{App, BorrowAppContext as _, Global};
use serde::{Deserialize, Serialize};

use super::AppState;

const FILE: &str = "follows.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Followed {
    pub name: String,
    /// When you followed them, Unix seconds.
    pub since: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct List {
    /// Most recently followed first.
    pub people: Vec<Followed>,
}

impl List {
    pub fn contains(&self, name: &str) -> bool {
        self.people.iter().any(|f| f.name == name)
    }

    /// Follow `name`, or stop; returns whether they are followed now.
    pub fn toggle(&mut self, name: &str, now: i64) -> bool {
        if let Some(at) = self.people.iter().position(|f| f.name == name) {
            self.people.remove(at);
            return false;
        }
        self.people.insert(0, Followed { name: name.to_string(), since: now });
        true
    }

    pub fn names(&self) -> Vec<String> {
        self.people.iter().map(|f| f.name.clone()).collect()
    }
}

struct Follows {
    list: List,
    path: PathBuf,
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
    cx.set_global(Follows { list, path });
}

pub fn list(cx: &App) -> &List {
    &cx.global::<Follows>().list
}

pub fn follows(name: &str, cx: &App) -> bool {
    cx.try_global::<Follows>().is_some_and(|f| f.list.contains(name))
}

/// Follow `name` or stop following, save, and repaint every Follow button.
/// Returns the message to show.
pub fn toggle(name: &str, cx: &mut App) -> String {
    let now = hn_cache::now();
    let followed = cx.update_global::<Follows, _>(|state, _| {
        let followed = state.list.toggle(name, now);
        save(&state.path, &state.list);
        followed
    });
    if followed {
        AppState::users(cx).update(cx, |users, cx| users.ensure_user(name, cx));
    }
    cx.refresh_windows();
    if followed {
        format!("Following {name}. Their posts are on the Following page.")
    } else {
        format!("Stopped following {name}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggling_keeps_newest_first() {
        let mut list = List::default();
        assert!(list.toggle("ann", 1));
        assert!(list.toggle("bo", 2));
        assert_eq!(list.names(), ["bo", "ann"]);
        assert!(!list.toggle("ann", 3));
        assert_eq!(list.names(), ["bo"]);
        assert!(list.contains("bo") && !list.contains("ann"));
    }
}

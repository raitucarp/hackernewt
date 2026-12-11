//! Mute and highlight, saved as `filters.json` in the app's data folder.
//! Muted stories (by a word in the title, a site or a person) are left out
//! of the feeds, the boards, Rising and Live activity; highlighted ones get
//! an amber edge and can be announced (see [`alerts`]). Everything stays on
//! this computer. A file that cannot be read is set aside as
//! `filters.json.bad` rather than overwritten.

pub mod alerts;
pub mod expiry;
mod rules;

use std::path::{Path, PathBuf};

use gpui_kit::{App, BorrowAppContext as _, Global};
use hn_api::Item;
pub use rules::{Kind, Rules, clean, has_words};
use serde::{Deserialize, Serialize};

use super::AppState;

const FILE: &str = "filters.json";

/// Which list a rule goes in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Mute,
    Highlight,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lists {
    #[serde(default)]
    pub mute: Rules,
    #[serde(default)]
    pub highlight: Rules,
    /// Leave comments alone: muted words and people hide stories only.
    #[serde(default)]
    pub keep_comments: bool,
    /// When timed mutes end (see [`expiry`]), by `Kind:value`.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub until: std::collections::BTreeMap<String, i64>,
}

impl Lists {
    pub fn get(&self, which: Which) -> &Rules {
        match which {
            Which::Mute => &self.mute,
            Which::Highlight => &self.highlight,
        }
    }

    fn get_mut(&mut self, which: Which) -> &mut Rules {
        match which {
            Which::Mute => &mut self.mute,
            Which::Highlight => &mut self.highlight,
        }
    }
}

pub struct Filters {
    lists: Lists,
    path: PathBuf,
}

impl Global for Filters {}

fn load(path: &Path) -> Lists {
    let Ok(text) = std::fs::read_to_string(path) else { return Lists::default() };
    serde_json::from_str(&text).unwrap_or_else(|err| {
        log::warn!("{} is not a filters file ({err}); keeping it as .bad", path.display());
        let _ = std::fs::rename(path, path.with_extension("json.bad"));
        Lists::default()
    })
}

fn save(path: &Path, lists: &Lists) {
    let write = || -> std::io::Result<()> {
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(lists).map_err(std::io::Error::other)?)?;
        std::fs::rename(&tmp, path)
    };
    if let Err(err) = write() {
        log::warn!("could not save {}: {err}", path.display());
    }
}

pub fn init(cx: &mut App) {
    let path = AppState::hub(cx).paths().data.join(FILE);
    cx.set_global(Filters { lists: load(&path), path });
    alerts::init(cx);
    expiry::start(cx);
}

pub fn lists(cx: &App) -> &Lists {
    &cx.global::<Filters>().lists
}

/// Whether `item` is muted: a story you asked not to see, or snoozed.
pub fn muted(item: &Item, cx: &App) -> bool {
    cx.try_global::<Filters>().is_some_and(|f| f.lists.mute.find(item).is_some()) || super::snooze::sleeping(item.id, cx)
}

/// Shown in lists: neither deleted, dead nor muted.
pub fn shows(item: &Item, cx: &App) -> bool {
    item.is_visible() && !muted(item, cx)
}

/// Why a comment is hidden (`“word”` or `@name`), unless it was shown on
/// request or comments aren't muted.
pub fn muted_comment(item: &Item, cx: &App) -> Option<String> {
    let filters = cx.try_global::<Filters>()?;
    if filters.lists.keep_comments || cx.try_global::<Revealed>().is_some_and(|r| r.0.contains(&item.id)) {
        return None;
    }
    filters.lists.mute.find_comment(item)
}

/// Comments shown anyway this session.
#[derive(Default)]
struct Revealed(std::collections::HashSet<hn_api::ItemId>);

impl Global for Revealed {}

/// Show a hidden comment.
/// Whether Show opened folded comment `id` this session.
pub fn revealed(id: hn_api::ItemId, cx: &App) -> bool {
    cx.try_global::<Revealed>().is_some_and(|r| r.0.contains(&id))
}

pub fn reveal(id: hn_api::ItemId, cx: &mut App) {
    cx.update_default_global::<Revealed, _>(|r, _| r.0.insert(id));
    cx.refresh_windows();
}

/// Turn hiding comments on or off.
pub fn set_keep_comments(keep: bool, cx: &mut App) {
    change(cx, |lists| std::mem::replace(&mut lists.keep_comments, keep) != keep);
}

/// What `item` is highlighted for (a word, a site or `@name`), if anything.
/// The words you highlight, lowercase.
pub fn highlight_words(cx: &App) -> Vec<String> {
    cx.try_global::<Filters>().map(|f| f.lists.highlight.words.clone()).unwrap_or_default()
}

pub fn highlight(item: &Item, cx: &App) -> Option<String> {
    cx.try_global::<Filters>().and_then(|f| f.lists.highlight.find(item))
}

fn change(cx: &mut App, f: impl FnOnce(&mut Lists) -> bool) -> bool {
    let changed = cx.update_global::<Filters, _>(|state, _| {
        let changed = f(&mut state.lists);
        if changed {
            save(&state.path, &state.lists);
        }
        changed
    });
    if changed {
        cx.refresh_windows();
    }
    changed
}

fn noun(which: Which) -> &'static str {
    match which {
        Which::Mute => "Muted",
        Which::Highlight => "Highlighting",
    }
}

/// Add what was typed to a list. Returns the message to show.
pub fn add(which: Which, kind: Kind, text: &str, cx: &mut App) -> Option<String> {
    let value = clean(kind, text)?;
    let shown = if kind == Kind::Person { format!("@{value}") } else { value.clone() };
    let added = change(cx, |lists| lists.get_mut(which).add(kind, value));
    Some(if added {
        format!("{} {shown}. Change it in Settings → Mute & highlight.", noun(which))
    } else {
        format!("{shown} is already there")
    })
}

/// Demo mode: start with `lists`.
pub fn set_demo(lists: &Lists, cx: &mut App) {
    let lists = lists.clone();
    change(cx, move |l| {
        *l = lists;
        true
    });
}

pub fn remove(which: Which, kind: Kind, value: &str, cx: &mut App) {
    change(cx, |lists| (which == Which::Mute && lists.until.remove(&expiry::key(kind, value)).is_some()) | lists.get_mut(which).remove(kind, value));
}

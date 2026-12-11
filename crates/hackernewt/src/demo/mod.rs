//! Demo mode: the app on made-up data, for screenshots and demos.
//!
//! `hackernewt --demo docs/demo/fixture.json` starts with a fresh data
//! folder of its own and answers every request from the fixture, so the
//! same command always draws the same screen. More flags pick what shows:
//!
//! * `--open <where>`: `feed:top|new|best|ask|show|jobs`, `item:<id>`,
//!   `user:<name>`, `domain:<host>`, `saved`, `inbox`, `rising`,
//!   `watching`, `submit`, `settings:<tab>`
//! * `--theme <name>`: e.g. `"Ember Day"`
//! * `--search <text>`: types `text` into the search box
//! * `--find <text>`: finds `text` in the thread that opens
//! * `--as <name>`: looks signed in as `name`; nothing is sent
//! * `--palette <text>`: opens the command palette with `text` typed in
//! * `--json <id>`: opens the JSON viewer on an item
//! * `--size <w>x<h>`: the window's size, in logical pixels
//! * `--offline`: looks offline (the badge shows; demo data still loads)
//!
//! The fixture may also say what to bookmark, whose replies the Inbox
//! watches and which stories to watch (`"app": { "saved": [ids], "inbox":
//! "name", "watching": [{ "id": id, "new": unread }], "visited": [{ "id":
//! id, "new": posted since }], "filters": { "mute":
//! {..}, "highlight": {..} }, "recent_searches": [text], "notes": { id:
//! text } }`). Every story gets
//! a made-up score history, so its trend line has a shape at once.

mod apply;
mod args;
mod live_tabs;
mod trends;

use std::path::{Path, PathBuf};

use gpui_kit::{App, Global};
use hn_api::fixture::Fixture;
use hn_api::{Item, ItemId};
use hn_cache::{AppPaths, Sample};

pub use apply::{apply, in_window};
pub use args::Open;

/// What demo mode was asked to show, kept as a global once the app runs.
#[derive(Debug, Clone, Default)]
pub struct Demo {
    pub fixture: PathBuf,
    pub open: Option<Open>,
    pub theme: Option<String>,
    pub search: Option<String>,
    /// Text to find in the thread that opens.
    pub find: Option<String>,
    /// Look signed in as this name (nothing is ever sent).
    pub signed_in: Option<String>,
    pub palette: Option<String>,
    pub json: Option<ItemId>,
    pub size: Option<(f32, f32)>,
    /// Look offline.
    pub offline: bool,
    /// Filled in from the fixture before it moves into the hub.
    pub saved: Vec<Item>,
    pub inbox: Option<String>,
    pub following: Vec<String>,
    pub following_new: usize,
    /// Stories to watch and how many comments of each are unread.
    pub watching: Vec<(Item, i64)>,
    /// Last visits to stories, from the fixture's `visited`.
    pub visited: Vec<(ItemId, hn_cache::ReadMark)>,
    /// What to mute and highlight.
    pub filters: crate::state::filters::Lists,
    /// Recent searches to start with.
    pub recent_searches: Vec<String>,
    /// Notes on saved posts.
    pub notes: std::collections::BTreeMap<ItemId, String>,
    pub json_text: Option<String>,
    /// Made-up score history for each story (see `trends`).
    pub trends: Vec<(ItemId, Vec<Sample>)>,
    /// The demo's own data folder.
    pub paths: Option<AppPaths>,
    /// The fixture's whole `app` section: newer features seed themselves
    /// from their own key in it.
    pub extra: serde_json::Value,
}

impl Global for Demo {}

impl Demo {
    /// Demo settings from the command line; `None` without `--demo`.
    pub fn from_args() -> Option<Result<Self, String>> {
        args::parse(std::env::args().skip(1))
    }

    /// Load the fixture and make a fresh data folder for this run.
    pub fn start(&mut self) -> Result<(AppPaths, Fixture), String> {
        let fixture = Fixture::load(&self.fixture).map_err(|err| format!("{}: {err}", self.fixture.display()))?;
        let seed = args::seed(&self.fixture)?;
        let item = |id: ItemId| fixture.get_json(&hn_api::endpoints::item(id)).and_then(|v| serde_json::from_value::<Item>(v).ok());
        self.saved = seed.saved.into_iter().filter_map(item).collect();
        self.inbox = seed.inbox;
        self.following = seed.following;
        self.following_new = seed.following_new;
        self.filters = seed.filters;
        self.recent_searches = seed.recent_searches;
        self.notes = seed.notes;
        self.watching = seed.watching.into_iter().filter_map(|w| Some((item(w.id)?, w.new))).collect();
        self.visited = seed.visited.into_iter().filter_map(|v| visit(&item, v.id, v.new, v.ago.as_deref())).collect();
        self.json_text = self.json.and_then(item).and_then(|i| serde_json::to_string_pretty(&i).ok());
        self.trends = trends::curves(fixture.items(), hn_cache::now());
        self.extra = args::raw(&self.fixture);
        let paths = fresh_folder()?;
        self.paths = Some(paths.clone());
        Ok((paths, fixture))
    }
}

/// A last visit to `id` that leaves its `new` newest comments after it.
fn visit(item: &impl Fn(ItemId) -> Option<Item>, id: ItemId, new: i64, ago: Option<&str>) -> Option<(ItemId, hn_cache::ReadMark)> {
    let story = item(id)?;
    let (mut times, mut todo) = (Vec::new(), story.kids.clone());
    while let Some(kid) = todo.pop() {
        if let Some(comment) = item(kid) {
            times.push(comment.time);
            todo.extend(comment.kids);
        }
    }
    times.sort_unstable_by(|a, b| b.cmp(a));
    let before = times.get(usize::try_from(new).unwrap_or(0)).copied().unwrap_or(story.time);
    let at = ago.and_then(seconds).map_or(before, |secs| hn_cache::now() - secs);
    let seen = u32::try_from((story.descendants - new).max(0)).unwrap_or(0);
    Some((id, hn_cache::ReadMark { at, seen }))
}

/// Seconds in "45m", "5h", "3d" or "2w".
fn seconds(ago: &str) -> Option<i64> {
    let (n, unit) = ago.split_at(ago.find(|c: char| !c.is_ascii_digit())?);
    let unit = match unit {
        "m" => 60,
        "h" => 3600,
        "d" => 86_400,
        "w" => 604_800,
        _ => return None,
    };
    Some(n.parse::<i64>().ok()? * unit)
}

/// An empty data folder: the last demo's is wiped first.
fn fresh_folder() -> Result<AppPaths, String> {
    let root = std::env::temp_dir().join("hackernewt-demo");
    // Fails only when another demo still has it open; use a folder of our own.
    let root = match std::fs::remove_dir_all(&root) {
        Ok(()) => root,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => root,
        Err(_) => std::env::temp_dir().join(format!("hackernewt-demo-{}", std::process::id())),
    };
    let paths = AppPaths::under(&root);
    paths.ensure().map_err(|err| format!("cannot create {}: {err}", root.display()))?;
    Ok(paths)
}

pub fn get(cx: &App) -> Option<&Demo> {
    cx.try_global::<Demo>()
}

/// How a path in the data folder is shown. In demo mode, as a normal
/// install would have it, without this computer's user folder.
pub fn shown(path: &Path, cx: &App) -> String {
    let Some(rest) = get(cx).and_then(|d| d.paths.as_ref()).and_then(|p| path.strip_prefix(&p.data).ok()) else {
        return path.display().to_string();
    };
    let base = if cfg!(windows) {
        r"%LOCALAPPDATA%\HackerNewt\HackerNewt\data"
    } else if cfg!(target_os = "macos") {
        "~/Library/Application Support/dev.HackerNewt.HackerNewt"
    } else {
        "~/.local/share/hackernewt"
    };
    Path::new(base).join(rest).display().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_visit_leaves_the_newest_comments_after_it() {
        let item = |id: ItemId| {
            let kids = match id {
                1 => vec![2, 3],
                2 => vec![4],
                _ => vec![],
            };
            Some(Item { id, time: id as i64 * 100, kids, descendants: 3, ..Item::default() })
        };
        let (_, mark) = visit(&item, 1, 2, None).unwrap();
        assert_eq!((mark.at, mark.seen), (200, 1));
        assert_eq!(visit(&item, 1, 9, None).unwrap().1.at, 100);
    }
}

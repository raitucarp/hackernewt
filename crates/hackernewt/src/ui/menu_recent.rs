//! The right-click menu's recently used entries: the last few you chose
//! from its groups come back at the top of every post's menu, under
//! "Recent", so a habit is one click away. Kept in the cache's settings;
//! Settings, Data & sync turns the group off or forgets what it holds.
//!
//! The groups are built once more, off screen, while `collect` listens:
//! each entry offers itself as it's made, and the recent ones are taken
//! from those, so they act on the post the menu is for.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::{App, Global, Window};

use super::icons::AppIcon;
use crate::state::AppState;

const KEY: &str = "menu_recent";
const OFF: &str = "menu_recent_off";
/// Entries shown at the top.
pub const SHOWN: usize = 3;
/// Labels remembered, so a toggled entry ("Read later") can come back.
const KEPT: usize = 8;

pub type Run = Rc<dyn Fn(&mut Window, &mut App)>;
pub type Found = Vec<(&'static str, AppIcon, Run)>;

thread_local! {
    static OFFERED: RefCell<Option<Found>> = const { RefCell::new(None) };
}

#[derive(Default)]
struct Recent(Vec<String>);

impl Global for Recent {}

/// The group is turned off.
#[derive(Default)]
struct Off(bool);

impl Global for Off {}

pub fn init(cx: &mut App) {
    let labels: Vec<String> = AppState::hub(cx).store().setting(KEY).unwrap_or_default();
    cx.set_global(Recent(labels));
    let off = AppState::hub(cx).store().setting(OFF).unwrap_or_default();
    cx.set_global(Off(off));
}

/// Whether menus keep a Recent group.
pub fn on(cx: &App) -> bool {
    !cx.try_global::<Off>().is_some_and(|o| o.0)
}

/// Turn the group on or off; off, nothing more is remembered.
pub fn set_on(on: bool, cx: &mut App) {
    cx.set_global(Off(!on));
    write(OFF, &!on, cx);
    cx.refresh_windows();
}

/// Forget every entry remembered.
pub fn clear(cx: &mut App) {
    cx.set_global(Recent(Vec::new()));
    write(KEY, &Vec::<String>::new(), cx);
    cx.refresh_windows();
}

fn write<T: serde::Serialize>(key: &str, value: &T, cx: &App) {
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(key, value)
    {
        log::warn!("could not save the recent menu entries: {err}");
    }
}

/// The labels, most recent first.
pub fn labels(cx: &App) -> &[String] {
    cx.try_global::<Recent>().map_or(&[], |r| &r.0)
}

/// `label` was chosen: it moves to the front.
pub fn used(label: &str, cx: &mut App) {
    if !on(cx) {
        return;
    }
    let list = &mut cx.default_global::<Recent>().0;
    list.retain(|l| l != label);
    list.insert(0, label.to_string());
    list.truncate(KEPT);
    let list = list.clone();
    write(KEY, &list, cx);
}

/// Called by each entry as it's made; kept only while `collect` runs.
pub fn offer(label: &'static str, icon: AppIcon, run: &Run) {
    OFFERED.with(|o| {
        if let Some(found) = o.borrow_mut().as_mut() {
            found.push((label, icon, run.clone()));
        }
    });
}

/// Every entry `build` makes.
pub fn collect(build: impl FnOnce()) -> Found {
    OFFERED.with(|o| *o.borrow_mut() = Some(Vec::new()));
    build();
    OFFERED.with(|o| o.borrow_mut().take()).unwrap_or_default()
}

/// The entries of `found` used most recently, at most [`SHOWN`].
pub fn pick(found: Found, labels: &[String]) -> Found {
    let mut found = found;
    let mut out = Vec::new();
    for label in labels {
        if let Some(at) = found.iter().position(|(l, ..)| *l == label.as_str()) {
            out.push(found.swap_remove(at));
        }
        if out.len() == SHOWN {
            break;
        }
    }
    out
}

/// The demo's: `"app": { "menu_recent": ["Copy title", …] }`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    if let Some(labels) = app.get("menu_recent").and_then(|v| serde_json::from_value::<Vec<String>>(v.clone()).ok()) {
        cx.set_global(Recent(labels));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_latest_entries_that_apply() {
        let run: Run = Rc::new(|_, _| {});
        let found: Found = ["Copy title", "Read later", "Copy ID", "Open article"].iter().map(|l| (*l, AppIcon::Copy, run.clone())).collect();
        let labels: Vec<String> = ["Watch for new comments", "Open article", "Copy title", "Copy ID", "Read later"].iter().map(|l| l.to_string()).collect();
        let picked: Vec<&str> = pick(found, &labels).iter().map(|(l, ..)| *l).collect();
        assert_eq!(picked, ["Open article", "Copy title", "Copy ID"]);
        assert!(collect(|| offer("Copy title", AppIcon::Copy, &run)).len() == 1);
        offer("Copy ID", AppIcon::Copy, &run);
        assert!(collect(|| {}).is_empty());
    }
}

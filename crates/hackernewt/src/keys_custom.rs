//! Shortcuts you can change: each command's default keys are bound here,
//! and a key of your own replaces them (Settings → Shortcuts → Your
//! shortcuts). Changing one takes effect at once: the keys it had are
//! unbound for that command only, and the new one is bound after
//! everything else, so it wins over any other use of the same keys.

use std::collections::BTreeMap;

use gpui_kit::{Action, App, Global, KeyBinding, KeyBindingContextPredicate, Unbind};

use crate::keys::*;
use crate::state::AppState;

const KEY: &str = "shortcuts";
const MAC: bool = cfg!(target_os = "macos");

mod words;
pub use words::{from_keystroke, safe_anywhere, shown};

pub struct Command {
    pub id: &'static str,
    /// Its line in the shortcut sheet, which shows your key instead.
    pub label: &'static str,
    /// While reading only (the "Reader" context), or anywhere.
    pub reading: bool,
    pub keys: &'static [&'static str],
    action: fn() -> Box<dyn Action>,
}

macro_rules! cmd {
    ($id:literal, $label:literal, $reading:expr, $keys:expr, $action:expr) => {
        Command { id: $id, label: $label, reading: $reading, keys: $keys, action: || Box::new($action) }
    };
}

pub fn commands() -> [Command; 19] {
    [
        cmd!("palette", "Command palette", false, if MAC { &["cmd-p", "cmd-shift-p"] } else { &["ctrl-p", "ctrl-shift-p"] }, OpenPalette),
        cmd!("search", "Search", false, if MAC { &["cmd-k"] } else { &["ctrl-k"] }, FocusSearch),
        cmd!("settings", "Settings", false, if MAC { &["cmd-,"] } else { &["ctrl-,"] }, OpenSettings),
        cmd!("history", "History", false, if MAC { &["cmd-y"] } else { &["ctrl-h"] }, OpenHistory),
        cmd!("theme", "Dark / light theme", false, if MAC { &["cmd-shift-l"] } else { &["ctrl-shift-l"] }, ToggleTheme),
        cmd!("focus", "Focus mode: only the center column (Z while reading)", false, &["f11"], ToggleFocus),
        cmd!("back", "Back", false, if MAC { &["cmd-["] } else { &["alt-left"] }, GoBack),
        cmd!("forward", "Forward", false, if MAC { &["cmd-]"] } else { &["alt-right"] }, GoForward),
        cmd!("next", "Next story, post or reply", true, &["j", "down"], SelectNext),
        cmd!("prev", "Previous story, post or reply", true, &["k", "up"], SelectPrev),
        cmd!("open", "Open the selected thread or reply", true, &["enter"], OpenSelected),
        cmd!("open-link", "Open the link in your browser", true, &["o"], OpenLink),
        cmd!("save", "Save or unsave the selected story", true, &["s"], SaveSelected),
        cmd!("reply", "Reply to the selected story or comment", true, &["shift-r"], ReplySelected),
        cmd!("menu", "The selected post's menu (its right-click menu)", true, &["m", "shift-f10"], OpenMenu),
        cmd!("reader", "Reading mode: the article in a thread", true, &["r"], ToggleReader),
        cmd!("replies", "Collapse or expand a thread's replies", true, &["c"], ToggleReplies),
        cmd!("next-page", "Next / previous page; in a thread, new comment", true, &["n"], NextPage),
        cmd!("prev-page", "Previous page; in a thread, the previous new comment", true, &["p"], PrevPage),
    ]
}

/// The sheet's line for `c`: Next and previous page share one.
pub fn sheet_line(c: &Command) -> &'static str {
    if c.id == "prev-page" { "Next / previous page; in a thread, new comment" } else { c.label }
}

#[derive(Default)]
struct Custom(BTreeMap<String, String>);

impl Global for Custom {}

fn command(id: &str) -> Option<Command> {
    commands().into_iter().find(|c| c.id == id)
}

/// The keys `id` answers to now: yours, or its defaults less any another
/// command took.
pub fn keys(id: &str, cx: &App) -> Vec<String> {
    let custom = cx.try_global::<Custom>().map(|c| &c.0);
    if let Some(key) = custom.and_then(|c| c.get(id)) {
        return vec![key.clone()];
    }
    let taken = |k: &str| custom.is_some_and(|c| c.iter().any(|(other, key)| other != id && key == k));
    command(id).map(|c| c.keys.iter().filter(|k| !taken(k)).map(|k| k.to_string()).collect()).unwrap_or_default()
}

/// Whether `id`'s keys differ from its defaults (yours, or one taken).
pub fn changed(id: &str, cx: &App) -> bool {
    command(id).is_some_and(|c| keys(id, cx) != c.keys)
}

pub fn is_custom(id: &str, cx: &App) -> bool {
    cx.try_global::<Custom>().is_some_and(|c| c.0.contains_key(id))
}

fn bind(c: &Command, keys: &[String], unbind: bool, cx: &mut App) {
    let context = c.reading.then(|| std::rc::Rc::new(KeyBindingContextPredicate::parse(READER).expect("a valid context")));
    let bindings = keys.iter().filter_map(|key| {
        let action: Box<dyn Action> = if unbind { Box::new(Unbind((c.action)().name().into())) } else { (c.action)() };
        KeyBinding::load(key, action, context.clone(), false, None, cx).inspect_err(|err| log::warn!("can't bind {key}: {err}")).ok()
    });
    let bindings: Vec<KeyBinding> = bindings.collect();
    cx.bind_keys(bindings);
}

/// Bind every command's keys: the defaults, then yours over them.
pub fn init(cx: &mut App) {
    let saved: BTreeMap<String, String> = if crate::demo::get(cx).is_some() {
        BTreeMap::new()
    } else {
        AppState::hub(cx).store().setting(KEY).unwrap_or_default()
    };
    for c in commands() {
        let defaults: Vec<String> = c.keys.iter().map(|k| k.to_string()).collect();
        bind(&c, &defaults, false, cx);
    }
    cx.set_global(Custom::default());
    for (id, key) in saved {
        set(&id, Some(key), cx);
    }
}

/// Give `id` the key `key`, or its defaults back with `None`. A command
/// whose own key this was gets its defaults back.
pub fn set(id: &str, key: Option<String>, cx: &mut App) {
    if command(id).is_none() {
        return;
    }
    let custom = &mut cx.global_mut::<Custom>().0;
    let mut every: Vec<String> = custom.values().cloned().collect();
    custom.retain(|other, k| other == id || Some(&*k) != key.as_ref());
    match key {
        Some(key) => {
            every.push(key.clone());
            custom.insert(id.to_string(), key);
        }
        None => drop(custom.remove(id)),
    }
    // Every command drops every key it could have had, then takes the
    // ones it has now: later bindings win, so nothing old comes back.
    for c in commands() {
        let mut could: Vec<String> = c.keys.iter().map(|k| k.to_string()).collect();
        could.extend(every.iter().cloned());
        bind(&c, &could, true, cx);
        let now = keys(c.id, cx);
        bind(&c, &now, false, cx);
    }
    cx.refresh_windows();
    if crate::demo::get(cx).is_none()
        && let Err(err) = AppState::hub(cx).store().set_setting(KEY, &cx.global::<Custom>().0)
    {
        log::warn!("could not save your shortcuts: {err}");
    }
}

/// The command that answers to `key` now, other than `except`.
pub fn taken(key: &str, except: &str, cx: &App) -> Option<&'static str> {
    commands().into_iter().find(|c| c.id != except && keys(c.id, cx).iter().any(|k| k == key)).map(|c| c.label)
}

/// Demo mode: `"shortcuts": { "next": "x" }`.
pub fn set_demo(app: &serde_json::Value, cx: &mut App) {
    let Some(map) = app.get("shortcuts").and_then(|v| serde_json::from_value::<BTreeMap<String, String>>(v.clone()).ok()) else { return };
    map.into_iter().for_each(|(id, key)| set(&id, Some(key), cx));
}

#[cfg(test)]
mod tests;

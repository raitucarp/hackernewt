//! Keys in words: a pressed key as a binding, and a binding as the keys
//! to press in this platform's notation.

use gpui_kit::Keystroke;

use super::MAC;

/// A pressed key as a binding ("ctrl-shift-k"); `None` for a modifier alone.
pub fn from_keystroke(k: &Keystroke) -> Option<String> {
    if k.is_modifier_key() || k.key.is_empty() {
        return None;
    }
    let m = &k.modifiers;
    let mods = [(m.control, "ctrl-"), (m.alt, "alt-"), (m.shift, "shift-"), (m.platform && MAC, "cmd-")];
    Some(mods.iter().filter(|(on, _)| *on).map(|(_, s)| *s).collect::<String>() + &k.key)
}

/// Whether `key` holds Ctrl, Alt, Cmd or is a function key: needed anywhere,
/// so typing in a field isn't caught.
pub fn safe_anywhere(key: &str) -> bool {
    let last = key.rsplit('-').next().unwrap_or_default();
    ["ctrl-", "alt-", "cmd-"].iter().any(|m| key.contains(m)) || (last.starts_with('f') && last[1..].parse::<u8>().is_ok())
}

/// `key` as the keys to press, in this platform's words: ["Ctrl", "Shift", "K"].
pub fn shown(key: &str) -> Vec<String> {
    let (mods, last) = match key.strip_suffix("--") {
        Some(mods) => (mods, "-"),
        None => key.rsplit_once('-').unwrap_or(("", key)),
    };
    const WORDS: [(&str, &str); 11] = [
        ("ctrl", "Ctrl"),
        ("cmd", "⌘"),
        ("alt", if MAC { "⌥" } else { "Alt" }),
        ("shift", "Shift"),
        ("left", "←"),
        ("right", "→"),
        ("up", "↑"),
        ("down", "↓"),
        ("escape", "Esc"),
        ("pageup", "Page Up"),
        ("pagedown", "Page Down"),
    ];
    let word = |m: &str| match WORDS.iter().find(|(k, _)| *k == m) {
        Some((_, w)) => w.to_string(),
        None => m.chars().next().map_or_else(String::new, |c| c.to_uppercase().chain(m.chars().skip(1)).collect()),
    };
    mods.split('-').filter(|m| !m.is_empty()).chain([last]).map(word).collect()
}

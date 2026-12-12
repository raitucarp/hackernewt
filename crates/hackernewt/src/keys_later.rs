//! Read later from the keyboard: on the Saved page j/k select a card and
//! Enter opens it, as anywhere; Alt+↑/↓ move it in its collection's order
//! and Alt+Home/End to the top or bottom (one collection shown, nothing
//! filtered), D steps its read-by date through Today, Tomorrow, This
//! Friday, In a week and none, and T opens its tag picker. Anywhere you read, Ctrl+V (Cmd on macOS)
//! queues the Hacker News link on the clipboard, and Shift+Z snoozes the
//! selected story until tomorrow and Shift+H highlights a passage of the
//! selected comment (see `keep_keys`). All in the "Reader" context, so
//! typing in a field is safe.

use gpui_kit::{App, KeyBinding, actions};

use crate::keys::READER;

actions!(later, [MoveUp, MoveDown, MoveTop, MoveBottom, ReadByNext, PasteLater, SnoozeSelected, HighlightSelected, TagSelected]);

const MAC: bool = cfg!(target_os = "macos");

pub fn init(cx: &mut App) {
    let r = Some(READER);
    cx.bind_keys([
        KeyBinding::new("alt-up", MoveUp, r),
        KeyBinding::new("alt-down", MoveDown, r),
        KeyBinding::new("alt-home", MoveTop, r),
        KeyBinding::new("alt-end", MoveBottom, r),
        KeyBinding::new("d", ReadByNext, r),
        KeyBinding::new("t", TagSelected, r),
        KeyBinding::new(if MAC { "cmd-v" } else { "ctrl-v" }, PasteLater, r),
        KeyBinding::new("shift-z", SnoozeSelected, r),
        KeyBinding::new("shift-h", HighlightSelected, r),
    ]);
}

/// The rows the shortcut sheet and Settings show.
pub fn sheet_rows() -> Vec<(Vec<String>, &'static str)> {
    let k = |keys: &[&str]| keys.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    vec![
        (k(&["Alt", "↑", "↓"]), "Move the selected card up / down in its collection"),
        (k(&["Alt", "Home", "End"]), "Move it to the top / bottom"),
        (k(&["D"]), "Read by today, tomorrow, Friday, in a week, or no date"),
        (k(&["T"]), "Tag the selected card: type to find a tag, Enter puts it on"),
        (k(&[if MAC { "⌘" } else { "Ctrl" }, "V"]), "Read later the Hacker News link you copied"),
        (k(&["Shift", "Z"]), "Snooze the selected story until tomorrow"),
        (k(&["Shift", "H"]), "Highlight a passage of the selected comment"),
    ]
}

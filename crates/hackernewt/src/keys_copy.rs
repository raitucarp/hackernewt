//! Copy formats from the keyboard: Ctrl+Shift+1 to 9 (Cmd on macOS) copy
//! the selected story with your first nine copy formats (Settings,
//! Browser), wherever j and k select. Typing in a field is safe: they are
//! bound in the "Reader" context only.

use gpui_kit::{App, KeyBinding, actions};

use crate::keys::READER;

actions!(copy_as, [CopyAs1, CopyAs2, CopyAs3, CopyAs4, CopyAs5, CopyAs6, CopyAs7, CopyAs8, CopyAs9]);

const MAC: [&str; 9] = ["cmd-shift-1", "cmd-shift-2", "cmd-shift-3", "cmd-shift-4", "cmd-shift-5", "cmd-shift-6", "cmd-shift-7", "cmd-shift-8", "cmd-shift-9"];
const OTHERS: [&str; 9] = ["ctrl-shift-1", "ctrl-shift-2", "ctrl-shift-3", "ctrl-shift-4", "ctrl-shift-5", "ctrl-shift-6", "ctrl-shift-7", "ctrl-shift-8", "ctrl-shift-9"];

/// The keys for format `n` (from 0), as the sheet and Settings show them.
pub fn keys(n: usize) -> Vec<String> {
    let first = if cfg!(target_os = "macos") { "Cmd" } else { "Ctrl" };
    vec![first.to_string(), "Shift".to_string(), (n + 1).to_string()]
}

pub fn init(cx: &mut App) {
    let (r, k) = (Some(READER), if cfg!(target_os = "macos") { MAC } else { OTHERS });
    cx.bind_keys([
        KeyBinding::new(k[0], CopyAs1, r),
        KeyBinding::new(k[1], CopyAs2, r),
        KeyBinding::new(k[2], CopyAs3, r),
        KeyBinding::new(k[3], CopyAs4, r),
        KeyBinding::new(k[4], CopyAs5, r),
        KeyBinding::new(k[5], CopyAs6, r),
        KeyBinding::new(k[6], CopyAs7, r),
        KeyBinding::new(k[7], CopyAs8, r),
        KeyBinding::new(k[8], CopyAs9, r),
    ]);
}

#[cfg(test)]
mod tests {
    #[test]
    fn names_the_keys_from_one() {
        assert_eq!(super::keys(0).last().map(String::as_str), Some("1"));
        assert_eq!(super::keys(8).len(), 3);
    }
}

use super::*;
use gpui_kit::Keystroke;

#[test]
fn keys_read_in_plain_words() {
    assert_eq!(shown("ctrl-shift-k"), ["Ctrl", "Shift", "K"]);
    assert_eq!(shown("ctrl--"), ["Ctrl", "-"]);
    // macOS names the Alt key by its symbol.
    assert_eq!(shown("alt-left"), [if cfg!(target_os = "macos") { "⌥" } else { "Alt" }, "←"]);
    assert_eq!(shown("f11"), ["F11"]);
    assert_eq!(shown("j"), ["J"]);
}

#[test]
fn anywhere_keys_need_a_modifier() {
    assert!(safe_anywhere("ctrl-j"));
    assert!(safe_anywhere("f7"));
    assert!(!safe_anywhere("shift-j"));
    assert!(!safe_anywhere("j"));
    assert!(!safe_anywhere("f"));
}

#[test]
fn pressed_keys_become_bindings() {
    let k = Keystroke::parse("ctrl-shift-k").unwrap();
    assert_eq!(from_keystroke(&k).as_deref(), Some("ctrl-shift-k"));
    let ids: Vec<&str> = commands().iter().map(|c| c.id).collect();
    let mut unique = ids.clone();
    unique.dedup();
    assert_eq!(ids, unique, "command ids are unique");
}

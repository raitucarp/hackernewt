//! Every keyboard shortcut, grouped, in this platform's notation: the
//! Shortcuts tab of Settings, and the sheet that `?` opens anywhere.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, div, px};

use super::controls::{card, heading};
use crate::keys_custom;
use crate::theme::Palette;

const MOD: &str = if cfg!(target_os = "macos") { "⌘" } else { "Ctrl" };

/// A shortcut: its keys and what it does.
type Shortcut = (Vec<String>, &'static str);

/// Every group, with your keys in place of the defaults you changed.
fn groups(cx: &gpui_kit::App) -> [(&'static str, Vec<Shortcut>); 8] {
    let mut all = defaults();
    for (_, rows) in &mut all {
        for (keys, line) in rows.iter_mut() {
            let mine: Vec<_> = keys_custom::commands().into_iter().filter(|c| keys_custom::sheet_line(c) == *line).collect();
            if mine.iter().any(|c| keys_custom::changed(c.id, cx)) {
                let mut words: Vec<String> = Vec::new();
                for key in mine.iter().flat_map(|c| keys_custom::keys(c.id, cx)) {
                    words.extend(keys_custom::shown(&key));
                }
                *keys = words;
            }
        }
    }
    all
}

fn defaults() -> [(&'static str, Vec<Shortcut>); 8] {
    let m = |k: &str| vec![MOD.to_string(), k.to_string()];
    let (back, forward, history) = if cfg!(target_os = "macos") {
        (vec!["⌘".into(), "[".into()], vec!["⌘".into(), "]".into()], vec!["⌘".into(), "Y".into()])
    } else {
        (vec!["Alt".into(), "←".into()], vec!["Alt".into(), "→".into()], vec!["Ctrl".into(), "H".into()])
    };
    let k = |keys: &[&str]| keys.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    [
        (
            "Anywhere",
            vec![
                (m("P"), "Command palette"),
                (m("K"), "Search"),
                (m(","), "Settings"),
                (vec![MOD.into(), "Shift".into(), "L".into()], "Dark / light theme"),
                (back, "Back"),
                (forward, "Forward"),
                (history, "History"),
                (m("\\"), "Split view: threads beside the list"),
                (k(&["F11"]), "Focus mode: only the center column (Z while reading)"),
                (k(&["Ctrl", "Tab"]), "Next thread tab (Shift for the previous)"),
                (m("W"), "Close this thread tab"),
                (m("="), "Larger text"),
                (m("-"), "Smaller text"),
                (m("0"), "Default text size"),
            ],
        ),
        (
            "Reading (feeds, threads and every other page)",
            vec![
                (k(&["J", "↓"]), "Next story, post or reply"),
                (k(&["K", "↑"]), "Previous story, post or reply"),
                (k(&["Home", "End"]), "First / last story, post or reply"),
                (k(&["Enter"]), "Open the selected thread or reply"),
                (k(&["O"]), "Open the link in your browser"),
                (k(&["S"]), "Save or unsave the selected story"),
                (k(&["R"]), "Reading mode: the article in a thread"),
                (k(&["C"]), "Collapse or expand a thread's replies"),
                (k(&["N", "P"]), "Next / previous page; in a thread, new comment"),
                (k(&["Esc", "Backspace"]), "Back"),
                (k(&["/"]), "Search"),
                (k(&["?", "F1"]), "All keyboard shortcuts"),
                (m("Enter"), "Send the reply you're typing"),
            ],
        ),
        (
            "Finding in a thread",
            vec![(m("F"), "Find in this thread"), (k(&["Enter", "F3"]), "Next match"), (k(&["Shift", "Enter"]), "Previous match"), (k(&["Esc"]), "Close the find bar")],
        ),
        ("Search results", vec![(k(&["↑", "↓"]), "Highlight the previous / next result"), (k(&["Enter"]), "Open the highlighted result"), (k(&["Esc"]), "Close the results")]),
        (
            "Switch feed",
            vec![
                (k(&["1"]), "Top"),
                (k(&["2"]), "New"),
                (k(&["3"]), "Best"),
                (k(&["4"]), "Ask HN"),
                (k(&["5"]), "Show HN"),
                (k(&["6"]), "Jobs"),
                (k(&["7"]), "Rising"),
                (k(&["8"]), "Watching"),
            ],
        ),
        ("Go to (G, then a letter)", crate::keys_goto::sheet_rows()),
        ("Copy the selected story", vec![(crate::keys_copy::keys(0), "With copy format 1"), (crate::keys_copy::keys(8), "… to copy format 9")]),
        ("Read later, snoozing and highlights", crate::keys_later::sheet_rows()),
    ]
}

fn key(label: String, p: &Palette) -> impl IntoElement {
    div()
        .min_w(px(26.))
        .h(px(24.))
        .px(px(7.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .bg(p.surface)
        .border_1()
        .border_color(p.border)
        .border_b_2()
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(p.text)
        .child(label)
}

/// One shortcut: what it does, then its keys.
fn line(keys: Vec<String>, action: &'static str, p: &Palette) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .py(px(5.))
        .child(div().text_sm().text_color(p.text).child(action))
        .child(div().flex().flex_none().items_center().gap(px(4.)).children(keys.into_iter().map(|k| key(k, p))))
        .into_any_element()
}

/// The sheet `?` opens: every group, in three columns.
pub fn sheet(p: &Palette, cx: &gpui_kit::App) -> AnyElement {
    let group = |(title, rows): (&'static str, Vec<Shortcut>)| {
        let heading = div().pt(px(10.)).pb(px(2.)).text_xs().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.ember).child(title.to_uppercase());
        div().flex().flex_col().child(heading).children(rows.into_iter().map(|(keys, action)| line(keys, action, p)))
    };
    let [anywhere, reading, find, search, feeds, goto, copy, later] = groups(cx);
    let left = div().flex_1().flex().flex_col().child(group(anywhere)).child(group(reading));
    let middle = div().flex_1().flex().flex_col().child(group(feeds)).child(group(find)).child(group(search));
    let right = div().flex_1().flex().flex_col().child(group(goto)).child(group(copy)).child(group(later));
    div().flex().gap(px(32.)).child(left).child(middle).child(right).into_any_element()
}

pub fn list(p: &Palette, cx: &gpui_kit::App) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .children(groups(cx).into_iter().map(|(title, rows)| {
            let rows = rows.into_iter().map(|(keys, action)| {
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .py(px(9.))
                    .child(div().text_sm().text_color(p.text).child(action))
                    .child(div().flex().items_center().gap(px(4.)).children(keys.into_iter().map(|k| key(k, p))))
                    .into_any_element()
            });
            div().child(heading(title, p)).child(card(rows, p))
        }))
        .child(div().pt(px(8.)).text_xs().text_color(p.subtle).child("Reading keys work when the center column has focus — click a story once, or press Esc in a text field."))
        .into_any_element()
}

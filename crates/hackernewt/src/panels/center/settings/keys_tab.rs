//! The Shortcuts tab: the global hotkey, vim-style keys, then every
//! shortcut.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div, px};

use super::controls::{card, heading, row, switch};
use super::{desktop, shortcuts};

#[path = "key_rows.rs"]
mod key_rows;
use crate::state::prefs;
use crate::theme::Palette;

pub(super) fn tab(p: &Palette, cx: &App) -> AnyElement {
    div().flex().flex_col().gap(px(28.)).child(desktop::hotkey_section(p, cx)).child(vim(p, cx)).child(key_rows::section(p, cx)).child(shortcuts::list(p, cx)).into_any_element()
}

fn vim(p: &Palette, cx: &App) -> AnyElement {
    let on = prefs::get(cx).vim_keys;
    let rows = vec![
        row(
            "Vim-style keys",
            "gg and G go to the first and last, Ctrl+D and Ctrl+U move five at a time, h goes back, l opens, and / finds in a thread. J, K and the rest keep working.",
            switch("vim-keys", on, p, move |cx| prefs::update(cx, |prefs| prefs.vim_keys = !on)),
            p,
        )
        .into_any_element(),
    ];
    div().child(heading("Reading keys", p)).child(card(rows, p)).into_any_element()
}

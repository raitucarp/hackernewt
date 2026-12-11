//! The Right-click menu card under Data & sync: whether the menu keeps a
//! Recent group at its top, and a button that forgets what it holds.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div};

use super::super::controls::{card, heading, row, switch};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::menu_recent;
use crate::ui::pill::pill;

pub(in crate::panels::center::settings) fn section(p: &Palette, cx: &App) -> AnyElement {
    let (on, kept) = (menu_recent::on(cx), menu_recent::labels(cx).len());
    let hint = match kept {
        0 => "Nothing remembered yet.".to_string(),
        n => format!("Remembers the {n} {} you chose last.", crate::util::format::noun(n, "entry", "entries")),
    };
    let clear = pill("menu-recent-clear", "Clear", AppIcon::Close, false, p).when(kept == 0, |el| el.opacity(0.5)).on_click(|_, _, cx| menu_recent::clear(cx));
    let rows = [
        row(
            "Recent entries",
            "The entries you used last come back at the top of every post's menu, under Recent.",
            switch("menu-recent", on, p, move |cx| menu_recent::set_on(!on, cx)),
            p,
        )
        .into_any_element(),
        row("Forget them", hint, clear, p).into_any_element(),
    ];
    div().child(heading("Right-click menu", p)).child(card(rows, p)).into_any_element()
}

//! Carrying out what the palette's rows say: going to a page, a setting,
//! an action, a tag.

use gpui_kit::App;

use super::commands::{Command, Runner};
use crate::state::AppState;
use crate::state::settings_tab;

/// Carry out `command`. A search is left to the caller, which owns the box.
pub fn run(command: &Command, cx: &mut App) {
    match command {
        Command::Go(route) => AppState::go(route.clone(), cx),
        Command::Settings(tab) => settings_tab::open(*tab, cx),
        Command::ToggleTheme => crate::theme::toggle(cx),
        Command::TextSize(by) => {
            crate::theme::typography::step(by.map(|by| by as f32), cx);
        }
        Command::Back => AppState::nav(cx).update(cx, |nav, cx| nav.back(cx)),
        Command::Forward => AppState::nav(cx).update(cx, |nav, cx| nav.forward(cx)),
        Command::MarkRead(list) => {
            let ids = AppState::hub(cx).store().list(*list).map(|s| s.value).unwrap_or_default();
            use crate::state::reading;
            // Each story's visit before, so Undo can put it back.
            let before: Vec<_> = ids.iter().map(|id| (*id, reading::mark(*id, cx))).collect();
            let marked = reading::mark_all(&ids, cx);
            let said = format!("Marked {marked} {} in {} as read", crate::util::format::noun(marked, "story", "stories"), list.label());
            if let Some(window) = cx.active_window() {
                let undo = move |_: &mut gpui_kit::Window, cx: &mut App| before.iter().for_each(|(id, mark)| reading::set(*id, *mark, cx));
                let _ = window.update(cx, |_, window, cx| crate::ui::undo::offer(said, undo, window, cx));
            }
        }
        Command::Run(Runner(_, run)) => run(cx),
        Command::Switch(name) => crate::state::account::accounts::switch(name, cx),
        Command::Tag(page, tag) => super::tags::open(*page, tag, cx),
        Command::Search(_) => {}
    }
}

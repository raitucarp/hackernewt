//! The Updates card in About: turn the daily check on or off, check now,
//! and open the page of a newer release (even one skipped in the title bar).

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div};

use super::controls::{card, row, switch};
use crate::state::prefs;
use crate::state::update::{self, RUNNING, Status};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;
use crate::util::browser;

pub(super) fn updates_card(p: &Palette, cx: &App) -> Div {
    let on = prefs::get(cx).check_updates;
    let mut rows = vec![
        row(
            "Check for updates",
            "Once a day, asks GitHub for the newest version. Nothing is downloaded or installed for you.",
            switch("check-updates", on, p, move |cx| {
                prefs::update(cx, |p| p.check_updates = !on);
                if !on {
                    update::check(cx);
                }
            }),
            p,
        )
        .into_any_element(),
    ];
    if on {
        rows.push(status_row(update::status(cx), p));
    }
    card(rows, p)
}

fn status_row(status: Status, p: &Palette) -> AnyElement {
    let (label, hint) = match &status {
        Status::Unchecked => ("Not checked yet".to_string(), format!("You have {RUNNING}.")),
        Status::Checking => ("Checking…".to_string(), format!("You have {RUNNING}.")),
        Status::Latest => ("You're up to date".to_string(), format!("{RUNNING} is the newest version.")),
        Status::Newer(release) => (format!("HackerNewt {} is out", release.version()), format!("You have {RUNNING}. The release page has the notes and downloads.")),
        Status::Failed => ("Could not reach GitHub".to_string(), "The log file has the details. HackerNewt tries again tomorrow.".to_string()),
    };
    let control = match status {
        Status::Newer(release) => {
            let page = release.page().to_string();
            pill("update-download", format!("Get {}", release.version()), AppIcon::Download, true, p).on_click(move |_, _, cx| browser::open(&page, cx))
        }
        Status::Checking => pill("update-check", "Checking…", AppIcon::Refresh, false, p),
        _ => pill("update-check", "Check now", AppIcon::Refresh, false, p).on_click(|_, _, cx| update::check(cx)),
    };
    row(label, hint, control, p).into_any_element()
}

//! The Offline reading card under Data & sync: download the front page
//! every morning at an hour you choose, or now, and what the last
//! download brought (see `state::morning`), and whether it also puts Read
//! later in an e-book (see `state::morning_book`).

use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div};

use super::controls::{card, heading, row, switch};
use super::quiet::hour;
use crate::state::{ebook_folder, morning, morning_book, prefs};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

/// The hour offered when it is first turned on.
const EARLY: u8 = 7;

fn picker(now: u8) -> impl IntoElement {
    Button::new("offline-hour").label(hour(now)).outline().small().dropdown_menu(move |menu, _, cx| {
        let chosen = prefs::get(cx).offline_hour.unwrap_or(EARLY);
        (0..24u8).fold(menu, |menu, h| menu.item(PopupMenuItem::new(hour(h)).checked(h == chosen).on_click(move |_, _, cx| prefs::update(cx, |p| p.offline_hour = Some(h)))))
    })
}

/// What the last download brought, or how far this one is.
fn status(cx: &App) -> String {
    let state = morning::get(cx);
    if let Some((done, all)) = state.busy {
        return format!("Downloading story {} of {all}…", (done + 1).min(all));
    }
    let Some(last) = &state.last else { return "Nothing downloaded yet.".to_string() };
    let comments = last.items.saturating_sub(last.stories.len());
    format!(
        "Last download {}: {} stories, {} comments and {} articles.",
        crate::util::time::ago_phrase(last.at),
        last.stories.len(),
        crate::util::format::compact(comments as i64),
        last.articles
    )
}

pub(super) fn section(p: &Palette, cx: &App) -> AnyElement {
    let at = prefs::get(cx).offline_hour;
    let on = at.is_some();
    let busy = morning::get(cx).busy.is_some();
    let what = format!("The top {} stories of the front page, each with its whole thread and its article, so they read without a connection: on a train, say.", morning::STORIES);
    let mut rows = vec![
        row("Download every morning", what, switch("offline-on", on, p, move |cx| prefs::update(cx, |p| p.offline_hour = if on { None } else { Some(EARLY) })), p)
            .into_any_element(),
    ];
    if let Some(at) = at {
        rows.push(row("At", "On this computer's clock. If HackerNewt starts later in the day, the download runs then.", picker(at), p).into_any_element());
    }
    let book = morning_book::on(cx);
    let book_said = match ebook_folder::get(cx) {
        Some(_) => "After the download, the Read later stories you haven't opened go into one e-book, threads and all, straight into your e-reader folder.",
        None => "After the download, the Read later stories you haven't opened go into one e-book in your e-reader folder. Choose that folder under Data & sync first.",
    };
    rows.push(row("Also make a Read later e-book", book_said, switch("morning-book", book, p, move |cx| morning_book::set_on(!book, cx)), p).into_any_element());
    let label = if busy { "Downloading…" } else { "Download now" };
    let now = pill("offline-now", label, AppIcon::Download, false, p).on_click(|_, _, cx| morning::download(cx));
    rows.push(row("Now", status(cx), now, p).into_any_element());
    div().child(heading("Offline reading", p)).child(card(rows, p)).into_any_element()
}

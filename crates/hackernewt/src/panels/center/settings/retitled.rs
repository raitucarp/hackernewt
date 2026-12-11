//! The Retitled stories card under Data & sync: the latest stories whose
//! title changed, each with the title it had, a button that opens it and
//! one that forgets it; and a button that forgets them all.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px};

use super::super::controls::{card, heading, row};
use crate::state::{AppState, Route, retitled};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::{icon_pill, pill};

/// The most listed; the rest are still kept.
const SHOWN: usize = 8;

pub(in crate::panels::center::settings) fn section(p: &Palette, cx: &App) -> AnyElement {
    let all = retitled::list(cx);
    let store = AppState::items(cx).read(cx);
    let mut rows: Vec<AnyElement> = all
        .iter()
        .take(SHOWN)
        .map(|(id, edit)| {
            let (id, now) = (*id, store.get(*id).map_or_else(|| format!("Story {id}"), |i| i.title().to_string()));
            let hint = format!("Was: {} · noticed {}", edit.before, crate::util::time::ago_phrase(edit.seen));
            let open =
                icon_pill(SharedString::from(format!("retitled-open-{id}")), AppIcon::External, "Open the story", p).on_click(move |_, _, cx| AppState::go(Route::Item(id), cx));
            let forget =
                icon_pill(SharedString::from(format!("retitled-forget-{id}")), AppIcon::Close, "Forget its old title", p).on_click(move |_, _, cx| retitled::forget(Some(id), cx));
            row(now, hint, div().flex().gap(px(4.)).child(open).child(forget), p).into_any_element()
        })
        .collect();
    let said = match all.len() {
        0 => "None yet. A story whose title changes shows a Retitled chip, and is listed here.".to_string(),
        n if n > SHOWN => format!("{n} kept for a month; the latest {SHOWN} are listed."),
        n => format!("{n} kept for a month."),
    };
    let clear = pill("retitled-clear", "Forget all", AppIcon::Close, false, p).when(all.is_empty(), |el| el.opacity(0.5)).on_click(|_, _, cx| retitled::forget(None, cx));
    rows.push(row("Retitled stories", said, clear, p).into_any_element());
    div().child(heading("Retitled stories", p)).child(card(rows, p)).into_any_element()
}

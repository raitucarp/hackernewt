//! Under the Listen strip on Read later: how long the queue takes to read
//! (articles and comments), "Shortest first" to put the quick ones on top,
//!

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div, px};

use crate::state::collections::{self, Bookmark};
use crate::state::read_later::ID;
use crate::state::{AppState, reading_time};
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::util::format::noun;

/// The queue, with each story's minutes (article and comments) once it's
/// loaded.
fn queue(cx: &App) -> Vec<(Bookmark, Option<usize>)> {
    let store = AppState::items(cx).read(cx);
    let marks = collections::library(cx).get(ID).map(|c| c.items.clone()).unwrap_or_default();
    marks.into_iter().map(|b| (b.clone(), store.get(b.id).map(|item| reading_time::with_comments(item, cx)))).collect()
}

/// "About 42 min of reading", "About 1 h 5 min of reading".
pub fn total(minutes: usize) -> String {
    match minutes {
        0..60 => format!("About {minutes} min of reading"),
        m => format!("About {} h {} min of reading", m / 60, m % 60),
    }
}

/// The row, while Read later holds two stories or more.
pub(in crate::panels::center) fn strip(p: &Palette, cx: &App) -> Option<AnyElement> {
    let marks = queue(cx);
    if marks.len() < 2 {
        return None;
    }
    let minutes: usize = marks.iter().filter_map(|(_, m)| *m).sum();
    // Links whose article hasn't been measured yet count only their comments.
    let store = AppState::items(cx).read(cx);
    let untimed = marks.iter().filter_map(|(b, _)| store.get(b.id)).filter(|i| crate::state::articles::readable(i).is_some() && reading_time::article(i, cx).is_none()).count();
    let mut note = format!("{}, comments included", total(minutes));
    if untimed > 0 {
        note.push_str(&format!(" · {untimed} {} not timed yet", noun(untimed, "article", "articles")));
    }
    let row = div().flex().flex_none().items_center().gap(px(8.)).px(px(14.)).py(px(6.)).border_b_1().border_color(p.hairline).text_sm().text_color(p.muted);
    Some(row.child(glyph(AppIcon::Clock, 14., p.muted)).child(div().flex_1().min_w_0().truncate().child(note)).into_any_element())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals_in_minutes_and_hours() {
        assert_eq!([total(42), total(65)], ["About 42 min of reading", "About 1 h 5 min of reading"]);
    }
}

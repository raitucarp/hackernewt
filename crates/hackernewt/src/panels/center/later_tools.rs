//! Under the Listen strip on Read later: how long the queue takes to read
//! (articles and comments), "Shortest first" to put the quick ones on top,
//! and "Tidy up" to take out the stories you've read or saved over a month
//! ago. Each change offers Undo.

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Window, div, px};
use hn_api::ItemId;

use crate::state::collections::{self, Bookmark};
use crate::state::read_later::ID;
use crate::state::{AppState, reading, reading_time};
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;
use crate::util::format::noun;

const MONTH: i64 = 30 * 86_400;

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

/// The queue's ids, shortest read first; those without an estimate last.
pub fn shortest_first(queue: &[(Bookmark, Option<usize>)]) -> Vec<ItemId> {
    let mut ids: Vec<(ItemId, usize)> = queue.iter().map(|(b, m)| (b.id, m.unwrap_or(usize::MAX))).collect();
    ids.sort_by_key(|(_, m)| *m);
    ids.into_iter().map(|(id, _)| id).collect()
}

/// Change the library, say so, and offer to put it back.
fn change(said: String, window: &mut Window, cx: &mut App, f: impl FnOnce(&mut collections::Library)) {
    let before = collections::library(cx).clone();
    collections::update(cx, f);
    crate::ui::undo::offer(said, move |_, cx| collections::update(cx, |lib| *lib = before.clone()), window, cx);
}

fn tidy(read: usize, old: usize) -> AnyElement {
    Button::new("later-tidy")
        .label("Tidy up")
        .icon(Icon::default().path(AppIcon::Check.path()))
        .outline()
        .small()
        .rounded_full()
        .h(px(26.))
        .dropdown_menu(move |menu, _, _| {
            let read_label = format!("Remove the {read} you've read");
            let old_label = format!("Remove the {old} saved over a month ago");
            menu.item(PopupMenuItem::new(read_label).disabled(read == 0).on_click(|_, window, cx| {
                let now: Vec<ItemId> = queue(cx).iter().filter(|(b, _)| reading::mark(b.id, cx).is_some()).map(|(b, _)| b.id).collect();
                change(format!("Took {} read {} off Read later", now.len(), noun(now.len(), "story", "stories")), window, cx, |lib| {
                    lib.take_out(ID, |b| now.contains(&b.id));
                });
            }))
            .item(PopupMenuItem::new(old_label).disabled(old == 0).on_click(|_, window, cx| {
                let cut = hn_cache::now() - MONTH;
                let n = queue(cx).iter().filter(|(b, _)| b.added < cut).count();
                change(format!("Took {n} older {} off Read later", noun(n, "story", "stories")), window, cx, |lib| {
                    lib.take_out(ID, |b| b.added < cut);
                });
            }))
        })
        .into_any_element()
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
    let read = marks.iter().filter(|(b, _)| reading::mark(b.id, cx).is_some()).count();
    let old = marks.iter().filter(|(b, _)| b.added < hn_cache::now() - MONTH).count();
    let sort = pill("later-shortest", "Shortest first", AppIcon::ArrowUp, false, p).on_click(|_, window, cx| {
        let order = shortest_first(&queue(cx));
        change("Shortest first".into(), window, cx, |lib| {
            lib.arrange(ID, &order);
        });
    });
    let row = div().flex().flex_none().items_center().gap(px(8.)).px(px(14.)).py(px(6.)).border_b_1().border_color(p.hairline).text_sm().text_color(p.muted);
    Some(row.child(glyph(AppIcon::Clock, 14., p.muted)).child(div().flex_1().min_w_0().truncate().child(note)).child(sort).child(tidy(read, old)).into_any_element())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals_and_orders_by_minutes() {
        assert_eq!([total(42), total(65)], ["About 42 min of reading", "About 1 h 5 min of reading"]);
        let mark = |id| Bookmark { id, added: 0, title: String::new(), by: String::new() };
        let queue = [(mark(1), Some(12)), (mark(2), None), (mark(3), Some(4)), (mark(4), Some(12))];
        assert_eq!(shortest_first(&queue), [3, 1, 4, 2]);
    }
}

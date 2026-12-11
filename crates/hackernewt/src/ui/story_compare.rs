//! The same link's threads side by side, from "Compare" on a story's
//! "Discussed before" card: this thread and the three earlier ones with
//! the most points, each with its points, comments, poster, day and the
//! comment Hacker News ranks first. A column's title opens its thread.

use gpui_kit::component::WindowExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, SharedString, Window, div, px};
use hn_api::{Item, ItemId};

use crate::state::discussed::Earlier;
use crate::state::{AppState, Route};
use crate::theme::Palette;
use crate::ui::reach::Reach as _;
use crate::util::{format, html, time};

/// How many earlier threads sit beside this one.
const BESIDE: usize = 3;

fn fact(label: &str, value: String, p: &Palette) -> Div {
    div().flex().flex_col().child(div().text_xs().text_color(p.subtle).child(label.to_string())).child(div().text_sm().text_color(p.text).child(value))
}

fn column(id: ItemId, now: bool, fallback: &Earlier, store: &crate::state::ItemStore, p: &Palette) -> Div {
    let item = store.get(id);
    let get = |f: fn(&Item) -> i64, or: i64| item.map_or(or, f);
    let (points, comments) = (get(|i| i.score, fallback.points), get(|i| i.descendants, fallback.comments));
    let top = item.and_then(|i| i.kids.first()).and_then(|k| store.get(*k)).filter(|c| c.is_visible());
    let top = match top {
        Some(c) => format!("{}: {}", c.author(), html::excerpt(c.text.as_deref().unwrap_or_default(), 180)),
        None if item.is_some_and(|i| i.kids.is_empty()) => "No comments".into(),
        None => "Loading…".into(),
    };
    let per = if points > 0 { format!("{:.1}", comments as f64 * 100. / points as f64) } else { "—".into() };
    div()
        .w(px(210.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(12.))
        .rounded(px(14.))
        .border_1()
        .border_color(if now { p.ember } else { p.border })
        .child(
            div()
                .id(SharedString::from(format!("compare-{id}")))
                .flex()
                .flex_col()
                .cursor_pointer()
                .reach("Open this thread", p)
                .on_click(move |_, window, cx| {
                    window.close_dialog(cx);
                    AppState::go(Route::Item(id), cx);
                })
                .child(div().text_xs().text_color(if now { p.ember } else { p.subtle }).child(if now {
                    "This thread".to_string()
                } else {
                    time::day_heading(fallback.time, hn_cache::now())
                }))
                .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).hover(|el| el.underline()).child(fallback.title.clone())),
        )
        .child(fact("Points", format::compact(points), p))
        .child(fact("Comments", format::compact(comments), p))
        .child(fact("Comments per 100 points", per, p))
        .child(fact("Posted by", item.map(|i| i.author().to_string()).unwrap_or_else(|| "…".into()), p))
        .child(fact("Top comment", top, p))
}

/// Load the threads, then the comment each ranks first.
fn load(ids: Vec<ItemId>, cx: &mut App) {
    cx.spawn(async move |cx| {
        for _ in 0..20 {
            let wanted = cx.update(|cx| {
                let store = AppState::items(cx).read(cx);
                ids.iter()
                    .filter_map(|id| match store.get(*id) {
                        None => Some(*id),
                        Some(i) => i.kids.first().filter(|k| store.get(**k).is_none()).copied(),
                    })
                    .collect::<Vec<_>>()
            });
            if wanted.is_empty() {
                return;
            }
            cx.update(|cx| AppState::items(cx).update(cx, |store, cx| store.ensure(wanted, cx)));
            cx.background_executor().timer(std::time::Duration::from_millis(500)).await;
        }
    })
    .detach();
}

/// Open the comparison for `story` and its `earlier` threads.
pub fn open(story: &Item, earlier: Vec<Earlier>, window: &mut Window, cx: &mut App) {
    let mut beside: Vec<Earlier> = earlier;
    beside.sort_by_key(|b| std::cmp::Reverse(b.points));
    beside.truncate(BESIDE);
    let this = Earlier { id: story.id, title: story.title().to_string(), points: story.score, comments: story.descendants, time: story.time };
    load(beside.iter().map(|e| e.id).chain([this.id]).collect(), cx);
    window.open_dialog(cx, move |dialog, _, cx| {
        let p = *Palette::get(cx);
        let store = AppState::items(cx).read(cx);
        let row = div().flex().gap(px(10.)).child(column(this.id, true, &this, store, &p)).children(beside.iter().map(|e| column(e.id, false, e, store, &p)));
        dialog
            .title(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).child("The same link, side by side"))
            .w(px(960.))
            .child(div().flex().flex_col().gap(px(10.)).child(div().text_sm().text_color(p.muted).child("This thread beside the earlier ones with the most points.")).child(row))
    });
}

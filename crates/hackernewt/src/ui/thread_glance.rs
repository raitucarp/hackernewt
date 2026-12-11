//! A thread at a glance, from the "At a glance" button over its replies:
//! how many people talked, who talked most, the comments that drew the
//! most replies, the hours it was busiest, the words that kept coming up
//! (click one to find it in the thread), and the links people shared.
//! Comments not loaded yet load while the dialog is open.

use std::time::Duration;

use gpui_kit::component::WindowExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, SharedString, Window, div, px};
use hn_api::ItemId;

use crate::panels::center::thread_tree;
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;
use crate::ui::reach::Reach as _;
use crate::ui::user_name::UserName;
use crate::util::format::noun;
use crate::util::thread_stats::{self, Glance};

/// The story's comments, loaded and not yet.
fn read(story: ItemId, cx: &App) -> Option<(Glance, usize)> {
    let store = AppState::items(cx).read(cx);
    let root = store.get(story)?;
    let (found, missing) = thread_tree::walk(store, root);
    Some((thread_stats::of(root, &found), missing.len()))
}

/// Load what's missing, a round at a time, while there's more.
fn load(story: ItemId, cx: &mut App) {
    cx.spawn(async move |cx| {
        for _ in 0..40 {
            let missing = cx.update(|cx| {
                let store = AppState::items(cx).read(cx);
                let root = store.get(story)?.clone();
                Some(thread_tree::walk(store, &root).1)
            });
            match missing {
                Some(ids) if !ids.is_empty() => cx.update(|cx| AppState::items(cx).update(cx, |store, cx| store.ensure(ids, cx))),
                _ => return,
            }
            cx.background_executor().timer(Duration::from_millis(500)).await;
        }
    })
    .detach();
}

fn section(title: &str, p: &Palette) -> Div {
    div().flex().flex_col().gap(px(6.)).child(div().text_xs().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.subtle).child(title.to_uppercase()))
}

fn bar(share: f32, color: gpui_kit::Hsla, p: &Palette) -> Div {
    div().h(px(6.)).w(px(120.)).rounded_full().bg(p.surface_sunken).child(div().h_full().w(px(120. * share.clamp(0.03, 1.))).rounded_full().bg(color))
}

fn people(g: &Glance, p: &Palette) -> Div {
    let top = g.busiest.first().map_or(1, |b| b.1).max(1);
    section("Most active", p).children(g.busiest.iter().map(|(name, n)| {
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .text_sm()
            .child(div().w(px(220.)).overflow_hidden().child(UserName::new(format!("glance-{name}"), name.clone()).color(p.text)))
            .child(bar(*n as f32 / top as f32, p.ember, p))
            .child(div().text_color(p.muted).child(format!("{n} {}", noun(*n, "comment", "comments"))))
    }))
}

fn drew(g: &Glance, p: &Palette) -> Div {
    section("Drew the most replies", p).children(g.drew.iter().map(|d| {
        let id = d.id;
        div()
            .id(SharedString::from(format!("glance-drew-{id}")))
            .flex()
            .flex_col()
            .gap(px(2.))
            .px(px(10.))
            .py(px(6.))
            .rounded(px(10.))
            .cursor_pointer()
            .hover(|el| el.bg(p.surface_hover))
            .reach("Open this comment", p)
            .on_click(move |_, window, cx| {
                window.close_all_dialogs(cx);
                AppState::go(Route::Item(id), cx);
            })
            .child(div().text_xs().text_color(p.muted).child(format!("{} · {} {}", d.by, d.replies, noun(d.replies, "reply", "replies"))))
            .child(div().text_sm().text_color(p.text).child(d.start.clone()))
    }))
}

fn hours(g: &Glance, p: &Palette) -> Div {
    let top = g.peak.map_or(1, |(_, n)| n).max(1);
    let said = match g.peak {
        Some((h, n)) => format!("Busiest {}–{} h after it was posted: {n} {}", h, h + 1, noun(n, "comment", "comments")),
        None => "No comments in its first day".into(),
    };
    let bars = div().flex().items_end().gap(px(3.)).h(px(56.)).children(g.hours.iter().enumerate().map(|(h, n)| {
        let peak = g.peak.is_some_and(|(at, _)| at == h);
        div()
            .id(SharedString::from(format!("glance-hour-{h}")))
            .w(px(14.))
            .h(px(4. + 52. * *n as f32 / top as f32))
            .rounded(px(3.))
            .bg(if peak { p.ember } else { gradient::with_alpha(p.ember, 0.4) })
            .reach(format!("Hour {}: {n} {}", h + 1, noun(*n, "comment", "comments")), p)
    }));
    section("When", p).child(bars).child(div().text_xs().text_color(p.muted).child(said))
}

/// The words used in the most comments; each finds itself in the thread.
fn words(story: ItemId, g: &Glance, p: &Palette) -> Div {
    section("Words that kept coming up", p).child(div().flex().flex_wrap().gap(px(6.)).children(g.words.iter().map(|(word, n)| {
        let find = word.clone();
        div()
            .id(SharedString::from(format!("glance-word-{word}")))
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(10.))
            .py(px(3.))
            .rounded_full()
            .border_1()
            .border_color(p.border)
            .text_sm()
            .text_color(p.text)
            .cursor_pointer()
            .hover(|el| el.bg(p.surface_hover))
            .reach(format!("Find “{word}” in the thread"), p)
            .on_click(move |_, window, cx| {
                window.close_all_dialogs(cx);
                crate::state::find_word::want(story, find.clone(), cx);
            })
            .child(word.clone())
            .child(div().text_xs().text_color(p.subtle).child(n.to_string()))
    })))
}

fn links(story: ItemId, g: &Glance, p: &Palette) -> AnyElement {
    let n = g.links.len();
    let open = pill("glance-links", "See the links", AppIcon::Link, false, p).on_click(move |_, window, cx| crate::ui::thread_links::open(story, window, cx));
    section("Links shared", p)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .text_sm()
                .text_color(p.muted)
                .child(glyph(AppIcon::Link, 13., p.lagoon))
                .child(div().flex_1().child(format!("{n} {} shared in the comments", noun(n, "link", "links"))))
                .when(n > 0, |el| el.child(open)),
        )
        .into_any_element()
}

/// Open the dialog for `story`.
pub fn open(story: ItemId, window: &mut Window, cx: &mut App) {
    let Some(title) = AppState::items(cx).read(cx).get(story).map(|i| i.title().to_string()) else { return };
    load(story, cx);
    window.open_dialog(cx, move |dialog, _, cx| {
        let p = *Palette::get(cx);
        let Some((g, missing)) = read(story, cx) else { return dialog };
        let loading = if missing > 0 { format!(" · loading {missing} more…") } else { String::new() };
        let line =
            format!("{} {} by {} {} · replies go {} deep{loading}", g.comments, noun(g.comments, "comment", "comments"), g.people, noun(g.people, "person", "people"), g.deepest);
        dialog.title(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).child(format!("At a glance: {title}"))).w(px(640.)).child(
            div()
                .id("glance")
                .max_h(px(700.))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(div().text_sm().text_color(p.muted).child(line))
                .child(people(&g, &p))
                .when(!g.drew.is_empty(), |el| el.child(drew(&g, &p)))
                .child(hours(&g, &p))
                .when(!g.words.is_empty(), |el| el.child(words(story, &g, &p)))
                .child(links(story, &g, &p)),
        )
    });
}

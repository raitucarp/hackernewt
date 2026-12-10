//! "Your posts" at the top of the Inbox: the watched user's stories from
//! the last two days, each with its points line, where it stands on the
//! front page, and its points and comments (see `state::progress`).

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px};
use hn_api::Item;

use crate::state::{AppState, Route, progress};
use crate::theme::{Palette, gradient};
use crate::ui::chip::{Chip, Tone};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;
use crate::util::{format, time};

pub(super) fn strip(p: &Palette, cx: &App) -> Option<AnyElement> {
    let posts = progress::recent(cx);
    if posts.is_empty() {
        return None;
    }
    let rows = posts.iter().map(|item| row(item, p, cx));
    Some(
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .p(px(14.))
            .rounded(px(16.))
            .border_1()
            .border_color(p.border)
            .bg(gradient::panel(p, 160.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .pb(px(4.))
                    .child(glyph(AppIcon::Chart, 15., p.ember))
                    .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child("Your posts"))
                    .child(div().flex_1())
                    .child(div().text_xs().text_color(p.subtle).child("The last two days, checked every five minutes")),
            )
            .children(rows)
            .into_any_element(),
    )
}

fn row(item: &Item, p: &Palette, cx: &App) -> AnyElement {
    let id = item.id;
    let key = SharedString::from(format!("progress-{id}"));
    let standing = match progress::rank(id, cx) {
        Some(rank) => Chip::new(format!("#{rank} on the front page"), Tone::Accent).into_any_element(),
        None => Chip::new("Not on the front page", Tone::Neutral).into_any_element(),
    };
    let facts = format!(
        "{} {} · {} {} · {}",
        format::compact(item.score),
        if item.score == 1 { "point" } else { "points" },
        format::compact(item.descendants),
        if item.descendants == 1 { "comment" } else { "comments" },
        time::ago(item.time)
    );
    div()
        .id(key.clone())
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(10.))
        .py(px(8.))
        .rounded(px(10.))
        .cursor_pointer()
        .reach(item.title.clone().unwrap_or_default(), p)
        .hover(|el| el.bg(p.surface_hover))
        .on_click(move |_, _, cx| AppState::go(Route::Item(id), cx))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(div().truncate().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(item.title().to_string()))
                .child(div().text_xs().text_color(p.muted).child(facts)),
        )
        .children(crate::ui::trend::mini(item, &key, cx))
        .child(standing)
        .into_any_element()
}

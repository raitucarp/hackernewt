//! "Your week" on History (see `state::weekly`): folded, one line with the
//! week's count and "See your week"; open, a card of tiles (stories read,
//! busiest day, minutes of articles, highlights, saved posts) and the week's
//! top sites, each opening its page, and Save as Markdown (see
//! `week_preview` and `week_save`). The Sunday notification opens it.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px};

use crate::state::weekly::{Pending, Week};
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;
use crate::ui::reach::Reach as _;
use crate::util::format;

pub(super) fn open(cx: &App) -> bool {
    cx.try_global::<Pending>().is_some_and(|p| p.0)
}

fn set_open(on: bool, cx: &mut App) {
    cx.set_global(Pending(on));
    cx.refresh_windows();
}

/// The line, or the card when open.
pub(super) fn section(week: &Week, p: &Palette, cx: &App) -> AnyElement {
    let wrap = div().px(px(16.)).pt(px(4.)).pb(px(8.));
    if !open(cx) {
        let trend = week.trend().map(|t| format!(" · {t}")).unwrap_or_default();
        let line = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(14.))
            .py(px(8.))
            .rounded(px(12.))
            .border_1()
            .border_color(p.border)
            .text_sm()
            .text_color(p.muted)
            .child(glyph(AppIcon::Calendar, 14., p.ember))
            .child(div().flex_1().min_w_0().truncate().child(format!("Your week: {} {} read{trend}", week.stories, format::noun(week.stories, "story", "stories"))))
            .child(pill("history-week-open", "See your week", AppIcon::Chart, false, p).on_click(|_, _, cx| set_open(true, cx)));
        return wrap.child(line).into_any_element();
    }
    let busiest = week.busiest.clone().map_or(("—".to_string(), "No stories yet".to_string()), |(day, n)| (day, format!("{n} {} opened", format::noun(n, "story", "stories"))));
    let tiles = div()
        .flex()
        .flex_wrap()
        .gap(px(10.))
        .child(tile(AppIcon::News, "Stories read", week.stories.to_string(), week.trend().unwrap_or_else(|| "The first week counted".into()), p))
        .child(tile(AppIcon::Calendar, "Busiest day", busiest.0, busiest.1, p))
        .child(tile(AppIcon::Clock, "Articles", minutes(week.minutes), "Of those whose length is known".into(), p))
        .child(tile(AppIcon::Highlight, "Highlights kept", week.highlights.to_string(), "Passages from comments and articles".into(), p))
        .child(tile(AppIcon::Bookmark, "Saved", week.saved.to_string(), "Posts you saved this week".into(), p));
    let sites = div().flex().flex_wrap().items_center().gap(px(6.)).child(div().text_xs().text_color(p.subtle).child("Most read")).children(week.sites.iter().map(|(site, n)| {
        let route = Route::Domain(site.clone());
        div()
            .id(SharedString::from(format!("history-week-site-{site}")))
            .px(px(10.))
            .py(px(3.))
            .rounded_full()
            .bg(p.surface)
            .text_xs()
            .text_color(p.text)
            .cursor_pointer()
            .reach(format!("Stories from {site}"), p)
            .hover(|el| el.bg(p.surface_hover))
            .on_click(move |_, _, cx| AppState::go(route.clone(), cx))
            .child(format!("{site} · {n}"))
    }));
    let head = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(glyph(AppIcon::Calendar, 16., p.ember))
        .child(div().flex_1().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child("Your week"))
        .child(div().text_xs().text_color(p.subtle).child("The last seven days"))
        .child({
            let kept = week.clone();
            pill("history-week-save", "Save as Markdown", AppIcon::Download, false, p).on_click(move |_, window, cx| super::week_preview::open(kept.clone(), window, cx))
        })
        .child(pill("history-week-close", "Hide", AppIcon::Close, false, p).on_click(|_, _, cx| set_open(false, cx)));
    let card = div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .p(px(16.))
        .rounded(px(16.))
        .border_1()
        .border_color(gradient::with_alpha(p.ember, 0.45))
        .bg(gradient::panel(p, 160.))
        .child(head)
        .child(tiles)
        .when(!week.sites.is_empty(), |el| el.child(sites));
    wrap.child(card).into_any_element()
}

/// "about 1 h 20 min", "about 12 min" or "—".
fn minutes(m: usize) -> String {
    match m {
        0 => "—".into(),
        m if m >= 60 => format!("{} h {} min", m / 60, m % 60),
        m => format!("{m} min"),
    }
}

fn tile(icon: AppIcon, label: &'static str, value: String, note: String, p: &Palette) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .min_w(px(150.))
        .flex_1()
        .p(px(12.))
        .rounded(px(12.))
        .bg(p.surface_sunken)
        .child(div().flex().items_center().gap(px(6.)).text_xs().text_color(p.subtle).child(glyph(icon, 12., p.subtle)).child(label))
        .child(div().text_xl().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child(value))
        .child(div().text_xs().text_color(p.muted).child(note))
}

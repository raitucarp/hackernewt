//! "Your reads" on a site's page: under the line about your reading from
//! it, a button opens the stories you've read from the site, latest
//! first, each with the day you last opened it and how long its article
//! takes (or the site's typical time, marked ≈). From History, so it
//! stays on this computer.

use std::collections::HashSet;

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Global, SharedString, div, px};
use hn_api::ItemId;

use crate::state::{AppState, Route, reading, reading_time};
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;
use crate::ui::reach::Reach as _;
use crate::util::format::noun;
use crate::util::time;

/// The most listed; History has the rest.
const MOST: usize = 12;

/// The sites whose reads are open.
#[derive(Default)]
struct Open(HashSet<String>);

impl Global for Open {}

/// One story read from the site.
struct Read {
    id: ItemId,
    title: String,
    at: i64,
    minutes: Option<(usize, bool)>,
}

/// The stories read from `site`, latest first.
fn reads(site: &str, cx: &App) -> Vec<Read> {
    let store = AppState::items(cx).read(cx);
    reading::history(cx)
        .into_iter()
        .filter_map(|(id, mark)| {
            let item = store.get(id).filter(|i| i.domain().as_deref() == Some(site))?;
            let minutes = reading_time::article(item, cx).map(|m| (m, false)).or_else(|| reading_time::typical(item, cx).map(|(m, ..)| (m, true)));
            Some(Read { id, title: item.title().to_string(), at: mark.at, minutes })
        })
        .collect()
}

/// "Your reads ▾", to show or hide the list.
pub fn toggle(site: &str, count: usize, p: &Palette, cx: &App) -> AnyElement {
    let open = cx.try_global::<Open>().is_some_and(|o| o.0.contains(site));
    let key = site.to_string();
    let label = if open { "Hide your reads".to_string() } else { format!("Your reads ({count})") };
    pill("domain-reads", label, AppIcon::Clock, open, p)
        .on_click(move |_, _, cx: &mut App| {
            let open = &mut cx.default_global::<Open>().0;
            if !open.remove(&key) {
                open.insert(key.clone());
            }
            cx.refresh_windows();
        })
        .into_any_element()
}

/// The list, when open.
pub fn list(site: &str, p: &Palette, cx: &App) -> Option<AnyElement> {
    cx.try_global::<Open>().filter(|o| o.0.contains(site))?;
    let all = reads(site, cx);
    let total: usize = all.iter().filter_map(|r| r.minutes.filter(|(_, guess)| !guess).map(|(m, _)| m)).sum();
    let now = hn_cache::now();
    let rows = all.iter().take(MOST).map(|read| row(read, now, p));
    let more = all.len().saturating_sub(MOST);
    let foot = match (more, total) {
        (0, 0) => String::new(),
        (0, t) => format!("About {t} min of articles in all"),
        (m, _) => format!("{m} more {} in History", noun(m, "story", "stories")),
    };
    let list = div()
        .id("domain-reads-list")
        .flex()
        .flex_col()
        .gap(px(2.))
        .px(px(6.))
        .children(rows)
        .when(!foot.is_empty(), |el| el.child(div().px(px(6.)).pt(px(4.)).text_xs().text_color(p.subtle).child(foot)));
    Some(list.into_any_element())
}

fn row(read: &Read, now: i64, p: &Palette) -> AnyElement {
    let id = read.id;
    let minutes = match read.minutes {
        Some((m, false)) => format!("{m} min"),
        Some((m, true)) => format!("≈ {m} min"),
        None => "—".into(),
    };
    div()
        .id(SharedString::from(format!("domain-read-{id}")))
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(6.))
        .py(px(5.))
        .rounded(px(8.))
        .cursor_pointer()
        .reach(format!("Open {}", read.title), p)
        .hover(|el| el.bg(p.surface_hover))
        .on_click(move |_, _, cx: &mut App| AppState::go(Route::Item(id), cx))
        .child(glyph(AppIcon::Thread, 12., p.subtle))
        .child(div().flex_1().min_w_0().truncate().text_sm().text_color(p.text).child(read.title.clone()))
        .child(div().flex_none().w(px(110.)).text_xs().text_color(p.subtle).text_right().child(time::day_heading(read.at, now)))
        .child(div().flex_none().w(px(64.)).text_xs().text_color(p.muted).text_right().child(minutes))
        .into_any_element()
}

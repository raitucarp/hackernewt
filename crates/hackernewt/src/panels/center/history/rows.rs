//! The History page's parts: its header with the filter, a heading for
//! each day, one line per story, and what shows when there's nothing.

use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, SharedString, div, px};
use hn_api::{Item, ItemId};
use hn_cache::ReadMark;

use super::HistoryView;
use crate::state::{AppState, Route, reading};
use crate::theme::{Palette, gradient};
use crate::ui::chip::{Chip, Tone};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;
use crate::ui::user_name::UserName;
use crate::util::{format, time};

/// "Export CSV…": the whole history as a spreadsheet file.
fn export(p: &Palette) -> AnyElement {
    crate::ui::pill::pill("history-export", "Export CSV…", AppIcon::Download, false, p).on_click(|_, window, cx| super::csv::export(window, cx)).into_any_element()
}

/// The lowercased words typed in the filter.
pub(super) fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_lowercase).collect()
}

/// Whether every word is in the story's title, site or poster.
pub(super) fn matches(words: &[String], item: &Item) -> bool {
    let hay = format!("{} {} {}", item.title(), item.domain().unwrap_or_default(), item.author()).to_lowercase();
    words.iter().all(|w| hay.contains(w.as_str()))
}

pub(super) fn header(count: usize, filter: &Entity<InputState>, p: &Palette) -> AnyElement {
    let badge =
        div().size(px(56.)).flex_none().flex().items_center().justify_center().rounded(px(16.)).bg(gradient::accent_soft(p, 135., 0.22)).child(glyph(AppIcon::Clock, 26., p.ember));
    let said = match count {
        0 => "Nothing read yet".to_string(),
        n => format!("{n} {} you've opened, latest first", format::noun(n, "story", "stories")),
    };
    let title = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(div().text_xl().font_weight(gpui_kit::FontWeight::EXTRA_BOLD).text_color(p.text).child("History"))
        .child(div().text_sm().text_color(p.muted).child(said))
        .child(div().text_xs().text_color(p.subtle).child("Opening a story adds it here. New comments since are counted."));
    let field = div()
        .id("history-filter")
        .flex_none()
        .w(px(230.))
        .h(px(30.))
        .rounded_full()
        .bg(if p.dark { p.surface } else { p.surface_sunken })
        .border_1()
        .border_color(p.border)
        .child(Input::new(filter).appearance(false).cleanable(true).prefix(div().pl(px(10.)).child(glyph(AppIcon::Search, 13., p.muted))).h(px(28.)));
    div()
        .flex()
        .items_center()
        .gap(px(14.))
        .px(px(20.))
        .pt(px(18.))
        .pb(px(14.))
        .mb(px(6.))
        .border_b_1()
        .border_color(p.hairline)
        .child(badge)
        .child(title)
        .when(count > 0, |el| el.child(field).child(export(p)))
        .child(super::csv_import::button(p))
        .into_any_element()
}

fn note(lines: [&'static str; 2], p: &Palette) -> AnyElement {
    div().px(px(20.)).py(px(16.)).flex().flex_col().gap(px(4.)).text_sm().text_color(p.muted).children(lines).into_any_element()
}

pub(super) fn empty(p: &Palette) -> AnyElement {
    note(["The stories you open show up here, latest first.", "Open a thread from any feed and come back to find it again, with its new comments counted."], p)
}

pub(super) fn no_match(p: &Palette) -> AnyElement {
    note(["No story in your history matches.", "The search looks at titles, sites, who posted them, and the comments of each thread as kept on this computer."], p)
}

/// The rows, with a heading where the day changes.
pub(super) fn list(visits: &[(ItemId, ReadMark)], view: &HistoryView, p: &Palette, cx: &App) -> Vec<AnyElement> {
    let (now, store, nav) = (hn_cache::now(), AppState::items(cx).read(cx), &view.nav);
    let words = words(&view.filter.read(cx).value());
    let mut out = Vec::new();
    let mut last = String::new();
    for &(id, mark) in visits {
        let item = store.get(id).cloned();
        if item.as_ref().is_some_and(|i| !i.is_visible()) {
            continue;
        }
        let day = time::day_heading(mark.at, now);
        if day != last {
            out.push(div().px(px(12.)).pt(px(14.)).pb(px(4.)).text_xs().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.subtle).child(day.clone()).into_any_element());
            last = day;
        }
        out.push(match item {
            Some(item) => nav.ring(id, div().child(row(item, mark, crate::state::followups::get(id, cx), p)), p).into_any_element(),
            None => div().px(px(12.)).py(px(8.)).text_sm().text_color(p.subtle).child(format!("Loading story #{id}…")).into_any_element(),
        });
        out.extend(view.hits.get(&id).filter(|_| !words.is_empty()).map(|hits| super::hits::lines(hits, &words, p)));
    }
    out
}

/// One story: when you read it, its title and site, the poster and counts,
/// how many comments came since, and whether the poster answered.
fn row(item: Item, mark: ReadMark, follow: Option<crate::state::followups::FollowUp>, p: &Palette) -> AnyElement {
    let id = item.id;
    let fresh = mark.new_since(u32::try_from(item.descendants.max(0)).unwrap_or(u32::MAX));
    let title: SharedString = item.title().to_string().into();
    let tip = title.clone();
    let read_at = time::full(mark.at);
    let facts = format!(
        "· {} {} · {} {}",
        format::compact(item.score),
        format::noun(item.score.max(0) as usize, "point", "points"),
        format::compact(item.descendants),
        format::noun(item.descendants.max(0) as usize, "comment", "comments")
    );
    let menu_item = item.clone();
    div()
        .id(SharedString::from(format!("history-{id}")))
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(12.))
        .py(px(8.))
        .rounded(px(10.))
        .cursor_pointer()
        .reach(item.title.clone().unwrap_or_default(), p)
        .hover(|el| el.bg(p.surface_hover))
        .on_click(move |_, _, cx| AppState::go(Route::Item(id), cx))
        .context_menu(move |menu, window, cx| {
            let title = menu_item.title().to_string();
            crate::ui::item_menu::for_item(menu, &menu_item, window, cx).separator().item(PopupMenuItem::new("Remove from History").on_click(move |_, window, cx| {
                reading::set(id, None, cx);
                crate::ui::undo::offer(format!("Removed “{title}” from History"), move |_, cx| reading::set(id, Some(mark), cx), window, cx);
            }))
        })
        .child(
            div()
                .id(SharedString::from(format!("history-at-{id}")))
                .w(px(44.))
                .flex_none()
                .text_xs()
                .text_color(p.subtle)
                .tooltip(move |window, cx| Tooltip::new(format!("Read {read_at}")).build(window, cx))
                .child(crate::ui::ago::ago(SharedString::from(format!("history-time-{id}")), mark.at)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .id(SharedString::from(format!("history-title-{id}")))
                        .flex()
                        .items_baseline()
                        .gap(px(8.))
                        .min_w_0()
                        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                        .child(div().min_w_0().truncate().text_base().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(title))
                        .children(item.domain().map(|d| crate::ui::domain::link(format!("history-domain-{id}"), d, p).flex_none().text_xs().text_color(p.subtle))),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(4.))
                        .text_xs()
                        .text_color(p.muted)
                        .child("by")
                        .child(UserName::new(format!("history-{id}"), item.author().to_string()).color(p.muted))
                        .child(facts),
                ),
        )
        .children(follow.map(|f| Chip::new(format!("{} answered ×{}", f.poster, f.count), Tone::Violet)))
        .when(fresh > 0, |el| el.child(Chip::new(format!("+{fresh} new"), Tone::Accent)))
        .into_any_element()
}

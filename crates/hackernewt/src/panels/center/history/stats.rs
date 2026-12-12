//! "Your reading" over the history: stories opened on each of the last 14
//! days, the hours you read at, and your top sites (see
//! `state::reading_stats`). A site lists only its stories (see `site`). The header holds the
//! daily goal (see `state::reading_goal`) and today's progress toward it.

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px, relative};

use crate::state::reading_goal;
use crate::state::reading_stats::{DAYS, Stats};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;
use crate::util::format;

const CHART: f32 = 64.;

pub(super) fn card(stats: &Stats, goal: u32, picked: Option<&str>, p: &Palette) -> AnyElement {
    let (week, last) = (stats.this_week(), stats.last_week());
    let trend = match (week, last) {
        (_, 0) => String::new(),
        (w, l) if w >= l => format!(" · up {}% on last week", (w - l) * 100 / l),
        (w, l) => format!(" · down {}% on last week", (l - w) * 100 / l),
    };
    let streak = match stats.streak {
        0 | 1 => String::new(),
        n => format!(" · {n} days in a row"),
    };
    let days = section("Last two weeks", format!("{week} this week{trend}{streak}"), bars("stats-day", &stats.days, day_label, p), p);
    let hours = section("When you read", peak(&stats.hours), bars("stats-hour", &stats.hours, |h| format!("{h:02}:00"), p), p);
    let top = stats.sites.first().map_or(1, |(_, n)| *n).max(1);
    let sites = div().flex().flex_col().gap(px(6.)).children(stats.sites.iter().map(|(site, n)| site_row(site, *n, top, picked == Some(site.as_str()), p)));
    let sites = section("Top sites", if stats.sites.is_empty() { "No links read yet".into() } else { String::new() }, sites.into_any_element(), p);
    div()
        .id("reading-stats")
        .mx(px(12.))
        .mb(px(12.))
        .p(px(16.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .rounded(px(16.))
        .border_1()
        .border_color(p.border)
        .bg(gradient::panel(p, 160.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(glyph(AppIcon::Chart, 15., p.ember))
                .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child("Your reading"))
                .child(div().flex_1())
                .child(div().text_xs().text_color(p.subtle).child("Each story counts once, on its last visit"))
                .children(goal_progress(stats.days[DAYS - 1], goal, p))
                .child(goal_button(goal, p)),
        )
        .child(div().flex().gap(px(22.)).child(days).child(hours).child(sites))
        .into_any_element()
}

fn section(title: &str, note: String, body: AnyElement, p: &Palette) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(div().text_xs().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.muted).child(title.to_string()))
        .child(body)
        .when(!note.is_empty(), |el| el.child(div().text_xs().text_color(p.subtle).child(note)))
        .into_any_element()
}

/// A row of bars, each with its count in a tooltip.
fn bars(id: &str, counts: &[u32], label: impl Fn(usize) -> String, p: &Palette) -> AnyElement {
    let most = counts.iter().copied().max().unwrap_or(0).max(1) as f32;
    let bar = |(i, n): (usize, &u32)| {
        let tip = format!("{}: {} {}", label(i), n, format::noun(*n as usize, "story", "stories"));
        let fill = if *n == 0 { p.hairline } else { gradient::with_alpha(p.ember, 0.35 + 0.65 * (*n as f32 / most)) };
        div()
            .id(SharedString::from(format!("{id}-{i}")))
            .flex_1()
            .h_full()
            .flex()
            .items_end()
            .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            .child(div().w_full().h(relative((*n as f32 / most).max(0.04))).rounded(px(3.)).bg(fill))
    };
    div().h(px(CHART)).flex().items_end().gap(px(3.)).children(counts.iter().enumerate().map(bar)).into_any_element()
}

/// Day `i` of the chart (today last).
fn day_label(i: usize) -> String {
    let at = hn_cache::now() - (DAYS - 1 - i) as i64 * 86_400;
    crate::util::time::day_heading(at, hn_cache::now())
}

/// Today's stories against the goal: a short bar and "3 of 5 today".
fn goal_progress(read: u32, goal: u32, p: &Palette) -> Option<AnyElement> {
    let said = reading_goal::progress(read, goal)?;
    let met = read >= goal;
    let fill = if met { p.lagoon } else { p.ember };
    let bar = div().w(px(64.)).h(px(6.)).rounded_full().bg(p.surface_sunken).child(div().h_full().w(relative((read as f32 / goal as f32).min(1.))).rounded_full().bg(fill));
    let text = div().text_xs().font_weight(gpui_kit::FontWeight::MEDIUM).text_color(if met { p.lagoon } else { p.text }).child(said);
    Some(div().id("stats-goal-progress").flex().items_center().gap(px(6.)).ml(px(10.)).child(bar).child(text).into_any_element())
}

/// "Daily goal: 5 ▾", to pick another or turn it off.
fn goal_button(goal: u32, p: &Palette) -> AnyElement {
    let label = if goal == 0 { "Set a daily goal".to_string() } else { format!("Daily goal: {goal}") };
    Button::new("stats-goal")
        .label(label)
        .icon(Icon::default().path(AppIcon::Check.path()))
        .outline()
        .small()
        .rounded_full()
        .h(px(24.))
        .when(goal > 0, |el| el.border_color(p.ember))
        .tooltip("How many stories you mean to read a day")
        .dropdown_menu(move |menu, _, cx| {
            let now = reading_goal::get(cx);
            reading_goal::CHOICES.iter().fold(menu, |menu, &n| {
                let label = if n == 0 { "Off".to_string() } else { format!("{n} stories a day") };
                menu.item(PopupMenuItem::new(label).checked(n == now).on_click(move |_, _, cx| reading_goal::set(n, cx)))
            })
        })
        .into_any_element()
}

/// When you read most, as a phrase.
fn peak(hours: &[u32; 24]) -> String {
    let Some((hour, n)) = hours.iter().enumerate().max_by_key(|(h, n)| (**n, std::cmp::Reverse(*h))) else { return String::new() };
    if *n == 0 {
        return String::new();
    }
    let part = match hour {
        5..=11 => "in the morning",
        12..=16 => "in the afternoon",
        17..=21 => "in the evening",
        _ => "at night",
    };
    format!("Mostly {part}, around {hour:02}:00")
}

fn site_row(site: &str, n: u32, top: u32, picked: bool, p: &Palette) -> AnyElement {
    let go = site.to_string();
    div()
        .id(SharedString::from(format!("stats-site-{site}")))
        .flex()
        .items_center()
        .gap(px(8.))
        .cursor_pointer()
        .reach(format!("Your stories from {site}"), p)
        .hover(|el| el.opacity(0.8))
        .on_click(move |_, window, cx: &mut App| super::site::pick(Some(go.clone()), window, cx))
        .child(
            div()
                .w(px(110.))
                .flex_none()
                .truncate()
                .text_xs()
                .text_color(if picked { p.lagoon } else { p.text })
                .when(picked, |el| el.font_weight(gpui_kit::FontWeight::BOLD))
                .child(site.to_string()),
        )
        .child(div().flex_1().h(px(6.)).rounded_full().bg(p.surface_sunken).child(div().h_full().w(relative(n as f32 / top as f32)).rounded_full().bg(p.lagoon)))
        .child(div().w(px(26.)).flex_none().text_xs().text_color(p.muted).text_right().child(n.to_string()))
        .into_any_element()
}

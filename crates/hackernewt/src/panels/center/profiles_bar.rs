//! The bar on the Profile Updates page: who to show (a chip per filter with
//! how many profiles match) and how to sort them. Both stay as chosen.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, SharedString, Stateful, div, px};
use hn_api::User;

use crate::state::people::{Circles, People, Show, Sort, matches};
use crate::state::prefs;
use crate::theme::{Palette, gradient};
use crate::ui::reach::Reach as _;

fn chip(id: String, label: &'static str, count: usize, active: bool, p: &Palette) -> Stateful<Div> {
    div()
        .id(SharedString::from(id))
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(12.))
        .h(px(30.))
        .rounded_full()
        .text_sm()
        .cursor_pointer()
        .reach(label, p)
        .border_1()
        .map(|el| {
            if active {
                el.bg(gradient::with_alpha(p.ember, 0.12)).border_color(p.ember).text_color(p.text)
            } else {
                el.border_color(p.border).text_color(p.muted).hover(|el| el.bg(p.surface_hover))
            }
        })
        .child(label)
        .child(div().text_xs().text_color(p.subtle).child(count.to_string()))
}

fn sort_tab(sort: Sort, active: bool, p: &Palette) -> Stateful<Div> {
    div()
        .id(SharedString::from(format!("people-sort-{sort:?}")))
        .flex()
        .items_center()
        .px(px(10.))
        .h(px(24.))
        .rounded_full()
        .text_xs()
        .cursor_pointer()
        .reach(sort.label(), p)
        .map(|el| {
            if active {
                el.bg(p.surface).text_color(p.text).font_weight(gpui_kit::FontWeight::MEDIUM).shadow_sm()
            } else {
                el.text_color(p.muted).hover(|el| el.text_color(p.text))
            }
        })
        .child(sort.label())
}

fn set(cx: &mut App, change: impl FnOnce(&mut People)) {
    prefs::update(cx, |prefs| change(&mut prefs.people));
}

/// The filters with their counts over `names`, and the sort switch.
pub fn bar<'a>(names: &[String], user: impl Fn(&str) -> Option<&'a User>, circles: &Circles, now: i64, p: &Palette, cx: &App) -> AnyElement {
    let people = prefs::get(cx).people;
    let filters = Show::ALL.map(|show| {
        let count = names.iter().filter(|n| matches(show, n, user(n), circles, now)).count();
        chip(format!("people-show-{show:?}"), show.label(), count, people.show == show, p)
            .tooltip(move |window, cx| Tooltip::new(show.hint()).build(window, cx))
            .on_click(move |_, _, cx| set(cx, |people| people.show = show))
    });
    let sorts = Sort::ALL.map(|sort| sort_tab(sort, people.sort == sort, p).on_click(move |_, _, cx| set(cx, |people| people.sort = sort)));
    let switch = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.))
        .child(div().text_xs().text_color(p.subtle).child("Sort"))
        .child(div().flex().items_center().gap(px(2.)).p(px(3.)).rounded_full().bg(p.surface_hover).children(sorts));
    div()
        .flex()
        .flex_none()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .px(px(14.))
        .py(px(10.))
        .border_b_1()
        .border_color(p.hairline)
        .child(div().flex().flex_wrap().gap(px(6.)).children(filters))
        .child(switch)
        .into_any_element()
}

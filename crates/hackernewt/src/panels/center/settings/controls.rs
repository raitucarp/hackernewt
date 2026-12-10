//! Small, consistent controls shared by every settings tab: a labelled
//! row, a switch, a segmented picker, a stepper and a card.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, ClickEvent, Div, SharedString, Stateful, Window, div, px};

use crate::theme::{Palette, gradient};
use crate::ui::icons::AppIcon;
use crate::ui::pill::icon_pill;
use crate::ui::reach::Reach as _;

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Label and hint on the left, the control on the right.
pub fn row(label: impl Into<SharedString>, hint: impl Into<SharedString>, control: impl IntoElement, p: &Palette) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(16.))
        .py(px(10.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(label.into()))
                .child(div().text_xs().text_color(p.subtle).child(hint.into())),
        )
        .child(div().flex_none().child(control))
}

/// A group of rows on a quiet surface, separated by hairlines.
pub fn card(rows: impl IntoIterator<Item = AnyElement>, p: &Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .px(px(16.))
        .py(px(4.))
        .rounded(px(14.))
        .bg(p.surface_sunken)
        .border_1()
        .border_color(p.hairline)
        .children(rows.into_iter().enumerate().map(|(ix, row)| div().when(ix > 0, |el| el.border_t_1().border_color(p.hairline)).child(row)))
}

/// An on/off switch.
pub fn switch(id: impl Into<SharedString>, on: bool, p: &Palette, toggle: impl Fn(&mut App) + 'static) -> Stateful<Div> {
    let id: SharedString = id.into();
    let label = id.replace('-', " ");
    div()
        .id(id)
        .w(px(38.))
        .h(px(22.))
        .p(px(3.))
        .flex()
        .items_center()
        .rounded_full()
        .cursor_pointer()
        .reach_as(gpui_kit::Role::Switch, label, p)
        .map(|el| {
            if on {
                el.bg(gradient::accent(p, 90.)).justify_end()
            } else {
                el.bg(p.surface_hover).border_1().border_color(p.border)
            }
        })
        .on_click(move |_, _, cx| toggle(cx))
        .child(div().size(px(16.)).rounded_full().bg(if on { p.on_accent } else { p.muted }))
}

/// One choice out of a few, as a segmented bar.
pub fn segmented<T: Clone + PartialEq + 'static>(id: &'static str, options: &[(T, &'static str)], current: &T, p: &Palette, pick: impl Fn(T, &mut App) + Clone + 'static) -> Div {
    div().flex().p(px(3.)).gap(px(2.)).rounded(px(10.)).bg(p.surface_hover).border_1().border_color(p.hairline).children(options.iter().enumerate().map(|(ix, (value, label))| {
        let active = value == current;
        let (value, pick) = (value.clone(), pick.clone());
        div()
            .id(SharedString::from(format!("{id}-{ix}")))
            .px(px(10.))
            .py(px(4.))
            .rounded(px(8.))
            .text_xs()
            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
            .cursor_pointer()
            .reach(*label, p)
            .map(|el| {
                if active {
                    el.bg(p.surface).text_color(p.text).shadow_sm()
                } else {
                    el.text_color(p.muted).hover(|el| el.text_color(p.text))
                }
            })
            .on_click(move |_, _, cx| pick(value.clone(), cx))
            .child(*label)
    }))
}

/// − value + ; the closures receive the app to change a preference.
pub fn stepper(id: impl Into<SharedString>, value: impl Into<SharedString>, p: &Palette, down: impl Fn(&mut App) + 'static, up: impl Fn(&mut App) + 'static) -> Div {
    let id: SharedString = id.into();
    let down: OnClick = Box::new(move |_, _, cx| down(cx));
    let up: OnClick = Box::new(move |_, _, cx| up(cx));
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .child(icon_pill(format!("{id}-down"), AppIcon::Minus, "Less", p).on_click(down))
        .child(
            div()
                .min_w(px(64.))
                .h(px(28.))
                .px(px(8.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.))
                .bg(p.surface)
                .border_1()
                .border_color(p.border)
                .text_sm()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(p.text)
                .child(value.into()),
        )
        .child(icon_pill(format!("{id}-up"), AppIcon::Plus, "More", p).on_click(up))
}

/// A heading above a group of controls.
pub fn heading(text: &'static str, p: &Palette) -> Div {
    div().pt(px(8.)).pb(px(6.)).text_xs().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.subtle).child(text.to_uppercase())
}

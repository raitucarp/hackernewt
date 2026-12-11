//! One row of the Mute & highlight cards: what the kind matches, the
//! rules already there as removable chips (a timed mute says how long it
//! has left), and an input to add another; then how many stories are
//! snoozed.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, ClickEvent, SharedString, Window, div, px};

use crate::state::filters::{self, Kind, Which};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;
use crate::ui::reach::Reach as _;

/// What the row's Add button does.
pub(super) type OnAdd = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub(super) struct RuleRow {
    pub which: Which,
    pub kind: Kind,
    /// Each rule, and what's left of it when it ends by itself.
    pub values: Vec<(String, Option<String>)>,
    pub input: AnyElement,
    pub add: OnAdd,
}

fn names(which: Which, kind: Kind) -> (&'static str, &'static str, &'static str) {
    let list = if which == Which::Mute { "mute" } else { "highlight" };
    match kind {
        Kind::Word => ("Words in titles", "Whole words or phrases, ignoring case.", list),
        Kind::Site => ("Sites", "The story's link, including subdomains.", list),
        Kind::Person => ("People", "Stories posted by them.", list),
    }
}

fn shown(kind: Kind, value: &str) -> String {
    if kind == Kind::Person { format!("@{value}") } else { value.to_string() }
}

/// A rule as a chip; its × takes it off the list.
fn rule_chip(which: Which, kind: Kind, (value, left): (String, Option<String>), p: &Palette) -> AnyElement {
    let color = if which == Which::Mute { p.muted } else { p.amber };
    let id = SharedString::from(format!("filter-{which:?}-{kind:?}-{value}"));
    let label = shown(kind, &value);
    let tip = label.clone();
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .pl(px(10.))
        .pr(px(4.))
        .py(px(2.))
        .rounded_full()
        .bg(gradient::with_alpha(color, if p.dark { 0.14 } else { 0.11 }))
        .border_1()
        .border_color(gradient::with_alpha(color, 0.22))
        .text_xs()
        .font_weight(gpui_kit::FontWeight::MEDIUM)
        .text_color(if which == Which::Mute { p.text } else { p.amber })
        .child(label.clone())
        .children(left.map(|left| div().text_color(p.subtle).font_weight(gpui_kit::FontWeight::NORMAL).child(format!("· {left}"))))
        .child(
            div()
                .id(id)
                .size(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .cursor_pointer()
                .reach(format!("Remove {tip}"), p)
                .hover(|el| el.bg(p.surface_hover))
                .tooltip(move |window, cx| Tooltip::new(format!("Remove {tip}")).build(window, cx))
                .on_click(move |_, _, cx| filters::remove(which, kind, &value, cx))
                .child(glyph(AppIcon::WinClose, 9., p.subtle)),
        )
        .into_any_element()
}

pub(super) fn rule_row(row: RuleRow, p: &Palette) -> AnyElement {
    let (label, hint, list) = names(row.which, row.kind);
    let empty = row.values.is_empty();
    let chips = row.values.into_iter().map(|v| rule_chip(row.which, row.kind, v, p));
    let add = row.add;
    div()
        .flex()
        .gap(px(16.))
        .py(px(12.))
        .child(
            div()
                .w(px(190.))
                .flex_none()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(label))
                .child(div().text_xs().text_color(p.subtle).child(hint)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div().flex().flex_wrap().gap(px(6.)).children(chips).when(empty, |el| el.child(div().text_xs().text_color(p.subtle).child(format!("Nothing to {list} yet")))),
                )
                .child(
                    div().flex().gap(px(8.)).child(div().flex_1().child(row.input)).child(
                        pill(SharedString::from(format!("filter-add-{:?}-{:?}", row.which, row.kind)), "Add", AppIcon::Plus, false, p).on_click(move |e, w, cx| add(e, w, cx)),
                    ),
                ),
        )
        .into_any_element()
}

/// "3 stories snoozed" and a way to wake them, while any are.
pub(super) fn snoozed(p: &Palette, cx: &App) -> Option<AnyElement> {
    let n = crate::state::snooze::count(cx);
    let what = if n == 1 { "1 story is snoozed".to_string() } else { format!("{n} stories are snoozed") };
    let wake = pill("snooze-wake-all", "Wake them all", AppIcon::Bell, false, p).on_click(|_, _, cx| crate::state::snooze::wake_all(cx));
    let text = div().flex_1().text_sm().text_color(p.muted).child(format!("{what}, out of your feeds until their time is up."));
    (n > 0).then(|| div().flex().items_center().gap(px(10.)).py(px(6.)).child(glyph(AppIcon::Later, 14., p.subtle)).child(text).child(wake).into_any_element())
}

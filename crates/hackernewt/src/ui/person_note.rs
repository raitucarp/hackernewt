//! Your note on someone, as a small tag beside their name, and the
//! Note line on their hover card (see `state::person_notes`).

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px};

use crate::state::person_notes;
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

/// The tag after a name: the note, cut short; the whole note on hover.
pub fn tag(id: &SharedString, name: &str, p: &Palette, cx: &App) -> Option<AnyElement> {
    let note = person_notes::get(name, cx)?;
    let short: String = if note.chars().count() > 20 {
        format!("{}…", note.chars().take(19).collect::<String>())
    } else {
        note.clone()
    };
    let tip: SharedString = format!("Your note: {note}").into();
    Some(
        div()
            .id(SharedString::from(format!("{id}-note")))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(3.))
            .px(px(6.))
            .h(px(18.))
            .rounded(px(6.))
            .bg(gradient::with_alpha(p.violet, 0.14))
            .text_xs()
            .text_color(p.violet)
            .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            .child(glyph(AppIcon::Tag, 10., p.violet))
            .child(short)
            .into_any_element(),
    )
}

/// The note line and its Edit button, for the hover card and the profile.
pub fn line(name: &str, p: &Palette, cx: &App) -> AnyElement {
    let note = person_notes::get(name, cx);
    let who = name.to_string();
    let button = div()
        .id(SharedString::from(format!("note-edit-{name}")))
        .flex()
        .items_center()
        .gap(px(4.))
        .text_xs()
        .text_color(p.ember)
        .cursor_pointer()
        .reach(if note.is_some() { "Edit your note" } else { "Add a note" }, p)
        .hover(|el| el.underline())
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            person_notes::edit(&who, window, cx);
        })
        .child(if note.is_some() { "Edit note" } else { "Add a note" });
    let remove = note.is_some().then(|| {
        let who = name.to_string();
        div()
            .id(SharedString::from(format!("note-remove-{name}")))
            .text_xs()
            .text_color(p.subtle)
            .cursor_pointer()
            .reach("Remove your note", p)
            .hover(|el| el.underline())
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                person_notes::set(&who, "", cx);
            })
            .child("Remove")
    });
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_sm()
        .child(glyph(AppIcon::Tag, 13., if note.is_some() { p.violet } else { p.muted }))
        .child(div().flex_1().min_w_0().text_color(if note.is_some() { p.text } else { p.subtle }).child(note.unwrap_or_else(|| "No note yet".into())))
        .child(button)
        .children(remove)
        .into_any_element()
}

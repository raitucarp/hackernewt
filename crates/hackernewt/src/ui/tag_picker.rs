//! The tag picker: T on a selected saved card opens it. Every tag you use
//! shows as a chip, the card's own lit; typing narrows the chips, clicking
//! one puts it on the card or takes it off, and Enter does that to the
//! first chip left, or adds what's typed as a new tag. Esc or Done closes.

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, Focusable as _, SharedString, Window, div, px};
use hn_api::ItemId;

use crate::state::collections;
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;

/// The tags in `all` holding `query`, those starting with it first.
pub fn matching(all: &[(String, usize)], query: &str) -> Vec<String> {
    let query = query.trim().to_lowercase();
    let mut found: Vec<&String> = all.iter().map(|(tag, _)| tag).filter(|tag| tag.to_lowercase().contains(&query)).collect();
    found.sort_by_key(|tag| !tag.to_lowercase().starts_with(&query));
    found.into_iter().cloned().collect()
}

/// Put `tag` on saved post `id`, or take it off.
fn toggle(id: ItemId, tag: &str, cx: &mut App) {
    collections::update(cx, |lib| {
        let mut tags = lib.tags(id).to_vec();
        match tags.iter().position(|t| t.eq_ignore_ascii_case(tag)) {
            Some(at) => drop(tags.remove(at)),
            None => tags.push(tag.to_string()),
        }
        lib.set_tags(id, tags);
    });
    if collections::library(cx).tags(id).iter().any(|t| t.eq_ignore_ascii_case(tag)) {
        crate::state::recent_tags::note(crate::state::recent_tags::On::Saved, tag, cx);
    }
}

/// Enter: the first chip left, or what's typed as a new tag.
fn enter(id: ItemId, input: &Entity<InputState>, window: &mut Window, cx: &mut App) {
    let typed = input.read(cx).value().to_string();
    let first = matching(&collections::library(cx).all_tags(), &typed).into_iter().next();
    let Some(tag) = first.or_else(|| collections::tags::clean(&typed)) else { return };
    toggle(id, &tag, cx);
    input.update(cx, |state, cx| state.set_value(String::new(), window, cx));
    window.refresh();
}

pub fn open(id: ItemId, window: &mut Window, cx: &mut App) {
    let input = cx.new(|cx| InputState::new(window, cx).placeholder("Type to find a tag; Enter puts it on"));
    let typed = input.clone();
    window
        .subscribe(&input, cx, move |_, event: &InputEvent, window, cx| match event {
            InputEvent::PressEnter { .. } => enter(id, &typed, window, cx),
            InputEvent::Change => window.refresh(),
            _ => {}
        })
        .detach();
    let focus = input.read(cx).focus_handle(cx);
    window.open_dialog(cx, move |dialog, _, cx| {
        let p = *Palette::get(cx);
        let lib = collections::library(cx);
        let (on, query) = (lib.tags(id).to_vec(), input.read(cx).value().to_string());
        let found = matching(&lib.all_tags(), &query);
        let chips = found.iter().enumerate().map(|(ix, tag)| chip(id, ix, tag, on.iter().any(|t| t.eq_ignore_ascii_case(tag)), &p));
        let none = (found.is_empty()).then(|| {
            let said = collections::tags::clean(&query).map_or("No tags yet: type one and press Enter".to_string(), |t| format!("Press Enter to add “{t}”"));
            div().text_xs().text_color(p.subtle).child(said)
        });
        let body = div().flex().flex_col().gap(px(10.)).child(Input::new(&input)).child(div().flex().flex_wrap().gap(px(6.)).children(chips)).children(none);
        dialog
            .title(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).child("Tags"))
            .w(px(460.))
            .child(body)
            .footer(div().flex().justify_end().child(pill("tag-pick-done", "Done", AppIcon::Check, true, &p).on_click(|_, window, cx| window.close_dialog(cx))))
    });
    window.focus(&focus, cx);
}

fn chip(id: ItemId, ix: usize, tag: &str, on: bool, p: &Palette) -> impl IntoElement {
    let name = tag.to_string();
    div()
        .id(SharedString::from(format!("tag-pick-{ix}")))
        .flex()
        .items_center()
        .gap(px(4.))
        .px(px(10.))
        .h(px(26.))
        .rounded_full()
        .border_1()
        .text_sm()
        .cursor_pointer()
        .map(|el| {
            if on {
                el.bg(gradient::with_alpha(p.violet, 0.16)).border_color(p.violet).text_color(p.text)
            } else {
                el.border_color(p.border).text_color(p.muted)
            }
        })
        .hover(|el| el.bg(p.surface_hover))
        .child(glyph(if on { AppIcon::Check } else { AppIcon::Tag }, 11., if on { p.violet } else { p.subtle }))
        .child(tag.to_string())
        .on_click(move |_, window, cx| {
            toggle(id, &name, cx);
            window.refresh();
        })
}

#[cfg(test)]
mod tests {
    #[test]
    fn finds_tags_holding_the_words_starts_first() {
        let all = [("databases", 3), ("rust", 2), ("trust", 1)].map(|(t, n)| (t.to_string(), n));
        assert_eq!(super::matching(&all, "rus"), ["rust", "trust"]);
        assert_eq!(super::matching(&all, "  ").len(), 3);
        assert!(super::matching(&all, "zig").is_empty());
    }
}

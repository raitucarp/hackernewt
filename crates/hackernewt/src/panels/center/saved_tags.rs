//! Tags on the Saved page: a row of your tags under the bar, each with how
//! many posts carry it (click one to show only those, again to show all),
//! and each card's own tags under it, which filter the same way. The pencil
//! beside a card's tags edits them (see `ui::save_menu::edit_tags`).

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, SharedString, Stateful, WeakEntity, div, px};
use hn_api::ItemId;

use super::SavedView;
use crate::state::collections;
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::masonry::Tile;
use crate::ui::reach::Reach as _;

fn chip(id: String, label: String, active: bool, p: &Palette) -> Stateful<Div> {
    div()
        .id(SharedString::from(id))
        .flex()
        .items_center()
        .gap(px(4.))
        .px(px(9.))
        .h(px(24.))
        .rounded_full()
        .text_xs()
        .cursor_pointer()
        .border_1()
        .map(|el| match active {
            true => el.bg(gradient::with_alpha(p.lagoon, 0.14)).border_color(p.lagoon).text_color(p.text),
            false => el.border_color(p.border).text_color(p.muted).hover(|el| el.bg(p.surface_hover)),
        })
        .child(label)
}

/// Show only posts tagged `tag`, or every post when it is already shown.
fn pick(view: &WeakEntity<SavedView>, tag: &str, cx: &mut gpui_kit::App) {
    crate::state::recent_tags::note(crate::state::recent_tags::On::Saved, tag, cx);
    let tag = tag.to_string();
    let _ = view.update(cx, |this, cx| {
        this.tag = if this.tag.as_deref() == Some(tag.as_str()) { None } else { Some(tag) };
        cx.notify();
    });
}

/// Every tag in use, as a row of chips; `None` while you have none.
pub(super) fn row(view: &SavedView, p: &Palette, cx: &mut Context<SavedView>) -> Option<AnyElement> {
    let tags = collections::library(cx).all_tags();
    if tags.is_empty() {
        return None;
    }
    let weak = cx.weak_entity();
    let chips = tags.into_iter().map(|(tag, n)| {
        let (handle, picked) = (weak.clone(), tag.clone());
        let active = view.tag.as_deref() == Some(tag.as_str());
        let tip = if active { "Show every post".to_string() } else { format!("Show only posts tagged #{tag}") };
        chip(format!("saved-tag-{tag}"), format!("#{tag}"), active, p)
            .reach(tip, p)
            .child(div().text_color(p.subtle).child(n.to_string()))
            .on_click(move |_, _, cx| pick(&handle, &picked, cx))
    });
    Some(
        div()
            .flex()
            .flex_none()
            .flex_wrap()
            .items_center()
            .gap(px(6.))
            .px(px(14.))
            .py(px(8.))
            .border_b_1()
            .border_color(p.hairline)
            .child(glyph(AppIcon::Tag, 13., p.subtle))
            .children(chips)
            .into_any_element(),
    )
}

/// `tile` with its tags under it, when it has any.
pub(super) fn under(tile: Tile, id: ItemId, tags: &[String], shown: Option<&str>, view: &WeakEntity<SavedView>, p: &Palette) -> Tile {
    if tags.is_empty() {
        return tile;
    }
    let chips = tags.iter().map(|tag| {
        let (view, picked) = (view.clone(), tag.clone());
        chip(format!("saved-card-tag-{id}-{tag}"), format!("#{tag}"), shown == Some(tag.as_str()), p)
            .reach(format!("Show only posts tagged #{tag}"), p)
            .on_click(move |_, _, cx| pick(&view, &picked, cx))
    });
    let edit = div()
        .id(SharedString::from(format!("saved-tags-edit-{id}")))
        .flex()
        .items_center()
        .justify_center()
        .size(px(24.))
        .rounded_full()
        .cursor_pointer()
        .reach("Edit tags", p)
        .hover(|el| el.bg(p.surface_hover))
        .on_click(move |_, window, cx| crate::ui::save_menu::edit_tags(id, window, cx))
        .child(glyph(AppIcon::Pencil, 12., p.subtle));
    let row = div().flex().flex_wrap().items_center().gap(px(4.)).px(px(4.)).children(chips).child(edit);
    let element = div().flex().flex_col().gap(px(6.)).child(tile.element).child(row).into_any_element();
    Tile { element, estimate: tile.estimate + 1, ..tile }
}

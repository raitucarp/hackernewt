//! Rearranging the left panel: drag a row onto another in its group to
//! put it there, or right-click it to move it up or down or hide it.
//! Settings → Appearance brings hidden rows back (see `state::left_rows`).

use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Render, SharedString, Window, div, px};

use crate::state::left_rows;
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};

/// A row being dragged.
#[derive(Clone)]
pub struct Dragged(pub &'static str);

/// What follows the pointer while dragging: the row's name.
struct Ghost(&'static str);

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(12.))
            .py(px(7.))
            .rounded(px(10.))
            .bg(p.surface)
            .border_1()
            .border_color(p.ember)
            .shadow(gradient::elevation(&p))
            .text_sm()
            .text_color(p.text)
            .child(glyph(AppIcon::Grip, 13., p.muted))
            .child(left_rows::label(self.0))
    }
}

fn same_group(a: &str, b: &str) -> bool {
    left_rows::PAGES.contains(&a) == left_rows::PAGES.contains(&b)
}

/// The rows of `group` to show, in your order, each made arrangeable.
pub fn ordered(group: &[&'static str], rows: &mut Vec<(&'static str, AnyElement)>, p: &Palette, cx: &App) -> Vec<AnyElement> {
    left_rows::shown(group, cx)
        .into_iter()
        .filter_map(|key| {
            let at = rows.iter().position(|(k, _)| *k == key)?;
            Some(wrap(key, rows.remove(at).1, p))
        })
        .collect()
}

/// `row` made draggable and droppable, with its right-click menu.
pub fn wrap(key: &'static str, row: AnyElement, p: &Palette) -> AnyElement {
    let ember = p.ember;
    div()
        .id(SharedString::from(format!("arrange-{key}")))
        .border_t_2()
        .border_color(gpui_kit::transparent_black())
        .on_drag(Dragged(key), |dragged, _, _, cx| {
            let label = dragged.0;
            cx.new(|_| Ghost(label))
        })
        .drag_over::<Dragged>(move |style, dragged, _, _| if same_group(dragged.0, key) && dragged.0 != key { style.border_color(ember) } else { style })
        .on_drop(move |dragged: &Dragged, _, cx| left_rows::move_before(dragged.0, key, cx))
        .context_menu(move |menu, _, _| {
            let item = |label: &'static str, icon: AppIcon, run: fn(&'static str, &mut App)| {
                PopupMenuItem::new(label).icon(gpui_kit::component::Icon::default().path(icon.path())).on_click(move |_, _, cx| run(key, cx))
            };
            menu.item(item("Move up", AppIcon::ArrowUp, |k, cx| left_rows::step(k, -1, cx)))
                .item(item("Move down", AppIcon::ArrowDown, |k, cx| left_rows::step(k, 1, cx)))
                .separator()
                .item(item("Hide this row", AppIcon::EyeOff, left_rows::hide))
        })
        .child(row)
        .into_any_element()
}

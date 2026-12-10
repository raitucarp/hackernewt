//! The Left panel card under Appearance: how to rearrange the rows, the
//! rows you hid (each with Show), and Reset order.

use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div};

use super::controls::{card, heading, row};
use crate::state::left_rows;
use crate::theme::Palette;

pub(super) fn section(p: &Palette, cx: &App) -> AnyElement {
    let reset = Button::new("left-reset").label("Reset order").outline().small().on_click(|_, _, cx| left_rows::reset(cx));
    let mut rows =
        vec![row("Rows", "Drag a row in the left panel onto another to move it there. Right-click a row to move it up or down, or hide it.", reset, p).into_any_element()];
    rows.extend(left_rows::hidden(cx).into_iter().map(|key| {
        let show = Button::new(SharedString::from(format!("left-show-{key}"))).label("Show").small().ghost().on_click(move |_, _, cx| left_rows::show(key, cx));
        row(left_rows::label(key), "Hidden from the left panel", show, p).into_any_element()
    }));
    div().child(heading("Left panel", p)).child(card(rows, p)).into_any_element()
}

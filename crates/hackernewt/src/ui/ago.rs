//! How long ago, as everywhere ("3h"), with the exact date and time on
//! hover.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{Div, ElementId, SharedString, Stateful, div};

use crate::util::time;

/// "3h", and "Monday, March 4, 2024 at 17:05" in a tooltip.
pub fn ago(id: impl Into<ElementId>, unix: i64) -> Stateful<Div> {
    let full: SharedString = time::full(unix).into();
    div().id(id.into()).flex_none().tooltip(move |window, cx| Tooltip::new(full.clone()).build(window, cx)).child(time::ago(unix))
}

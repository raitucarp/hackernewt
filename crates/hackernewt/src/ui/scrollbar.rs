//! Visible scrollbars for virtualized lists. The thumb can be dragged and
//! the track clicked to jump, besides the mouse wheel. Plain scroll areas
//! use `overflow_y_scrollbar()` from `gpui_kit::component::scroll` instead.

use gpui_kit::component::scroll::{Scrollbar, ScrollbarHandle};
use gpui_kit::prelude::*;
use gpui_kit::{Div, ElementId, div};

/// A vertical scrollbar laid over the parent, which must be `relative`
/// and the same size as the scrolled list.
pub fn overlay<H: ScrollbarHandle + Clone>(id: impl Into<ElementId>, handle: &H) -> Div {
    div().absolute().inset_0().child(Scrollbar::vertical(handle).id(id).viewport_from_layout())
}

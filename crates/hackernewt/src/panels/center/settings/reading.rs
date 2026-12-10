//! The Reading card under Appearance: the font posts and comments are set
//! in, and how wide threads and the article reader may grow.

use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::select::Select;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div, px};

use super::FontState;
use super::controls::{card, heading, row};
use crate::state::prefs::{self, ReadingWidth};
use crate::theme::Palette;

/// Full, Wide or Comfortable.
fn width_menu(now: ReadingWidth) -> impl IntoElement {
    Button::new("reading-width").label(now.label()).outline().small().dropdown_menu(move |menu, _, cx| {
        let now = prefs::get(cx).reading_width;
        ReadingWidth::ALL
            .into_iter()
            .fold(menu, |menu, width| menu.item(PopupMenuItem::new(width.label()).checked(width == now).on_click(move |_, _, cx| prefs::update(cx, |p| p.reading_width = width))))
    })
}

pub(super) fn section(font: &FontState, p: &Palette, cx: &App) -> AnyElement {
    let width = prefs::get(cx).reading_width;
    let rows = [
        row("Reading font", "Posts, comments and the article reader. The interface keeps its own font.", Select::new(font).w(px(280.)).menu_max_h(gpui_kit::rems(22.)), p)
            .into_any_element(),
        row("Reading width", "How wide threads and the article reader grow. Comfortable keeps lines short on a wide window.", width_menu(width), p).into_any_element(),
    ];
    div().child(heading("Reading", p)).child(card(rows, p)).into_any_element()
}

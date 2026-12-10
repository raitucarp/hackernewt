//! The "Light and dark" card over the theme gallery: switch by hand, follow
//! the system, or by the clock with the hour each side starts (see
//! `theme::auto`).

use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div};

use super::controls::{card, row, segmented};
use super::quiet::hour;
use crate::state::prefs;
use crate::theme::Palette;
use crate::theme::auto::Auto;

#[derive(Clone, Copy, PartialEq)]
enum Way {
    Manual,
    System,
    Clock,
}

fn set(auto: Auto, cx: &mut App) {
    prefs::update(cx, |p| p.theme_auto = auto);
    crate::theme::auto::now(cx);
}

/// An hour button for one side of the clock: `light` picks when light starts.
fn picker(id: &'static str, light: bool, (from, to): (u8, u8)) -> impl IntoElement {
    let shown = if light { from } else { to };
    Button::new(id).label(hour(shown)).outline().small().dropdown_menu(move |menu, _, _| {
        (0..24u8).fold(menu, |menu, h| {
            let auto = if light { Auto::Clock { light: h, dark: to } } else { Auto::Clock { light: from, dark: h } };
            menu.item(PopupMenuItem::new(hour(h)).checked(h == shown).on_click(move |_, _, cx| set(auto, cx)))
        })
    })
}

pub(super) fn section(p: &Palette, cx: &App) -> AnyElement {
    let auto = prefs::get(cx).theme_auto;
    let way = match auto {
        Auto::Manual => Way::Manual,
        Auto::System => Way::System,
        Auto::Clock { .. } => Way::Clock,
    };
    let options = [(Way::Manual, "By hand"), (Way::System, "Follow the system"), (Way::Clock, "By the clock")];
    let choose = segmented("theme-auto", &options, &way, p, |way, cx| {
        let auto = match way {
            Way::Manual => Auto::Manual,
            Way::System => Auto::System,
            Way::Clock => Auto::CLOCK,
        };
        set(auto, cx);
    });
    let hint = match way {
        Way::Manual => "The theme stays as you set it; Ctrl+Shift+L flips between your last light and dark themes.",
        Way::System => "Light or dark as your system is, switching when it does. Flipping by hand holds until the system changes.",
        Way::Clock => "Light by day and dark by night, at the hours below. Flipping by hand holds until the next change.",
    };
    let mut rows = vec![row("Light and dark", hint, choose, p).into_any_element()];
    if let Auto::Clock { light, dark } = auto {
        rows.push(row("Light from", "Your last light theme comes on at this hour.", picker("theme-light-at", true, (light, dark)), p).into_any_element());
        rows.push(row("Dark from", "Your last dark theme comes on at this hour.", picker("theme-dark-at", false, (light, dark)), p).into_any_element());
    }
    div().child(card(rows, p)).into_any_element()
}

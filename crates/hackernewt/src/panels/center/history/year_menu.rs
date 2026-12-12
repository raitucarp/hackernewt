//! The menu on Your year's "Save as image…": Save image… first, then wide
//! or square and the app's colours, light or dark (see `year_image`).

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, px};

use super::year_image::save;
use crate::state::flags;
use crate::ui::icons::AppIcon;

/// The button, with its menu of looks and Save.
pub(super) fn button() -> AnyElement {
    Button::new("reading-year-image")
        .label("Save as image…")
        .icon(Icon::default().path(AppIcon::Download.path()))
        .outline()
        .small()
        .rounded_full()
        .h(px(30.))
        .dropdown_menu(|menu, _, cx| {
            let (square, light, dark) = (flags::get(flags::YEAR_SQUARE, false, cx), flags::get(flags::YEAR_LIGHT, false, cx), flags::get(flags::YEAR_DARK, false, cx));
            let look = |label: &'static str, on: bool, set: fn(&mut App)| PopupMenuItem::new(label).checked(on).on_click(move |_, _, cx| set(cx));
            fn colours(cx: &mut App, light: bool, dark: bool) {
                flags::set(flags::YEAR_LIGHT, light, cx);
                flags::set(flags::YEAR_DARK, dark, cx);
            }
            menu.item(PopupMenuItem::new("Save image…").icon(Icon::default().path(AppIcon::Download.path())).on_click(|_, window, cx| save(window, cx)))
                .separator()
                .item(look("Wide", !square, |cx| flags::set(flags::YEAR_SQUARE, false, cx)))
                .item(look("Square, for social posts", square, |cx| flags::set(flags::YEAR_SQUARE, true, cx)))
                .separator()
                .item(look("In the app's colours", !light && !dark, |cx| colours(cx, false, false)))
                .item(look("Light", light, |cx| colours(cx, true, false)))
                .item(look("Dark", dark && !light, |cx| colours(cx, false, true)))
        })
        .into_any_element()
}

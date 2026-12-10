//! The bell in a thread's header: "Remind me" with a menu of times, or,
//! with a reminder set, when it is and a way to cancel it (see
//! `state::reminders`).

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{Icon, Sizable as _, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, px};

use crate::state::{AppState, Route, reminders};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;

pub(super) fn button(p: &Palette, cx: &App) -> Option<AnyElement> {
    let Route::Item(id) = AppState::nav(cx).read(cx).current().clone() else { return None };
    let item = AppState::items(cx).read(cx).get(id).filter(|i| i.title.is_some()).cloned()?;
    let set = reminders::get(id, cx);
    let label = match &set {
        Some(r) => format!("Reminder {}", reminders::when(r.at)),
        None => "Remind me".to_string(),
    };
    let button = Button::new("thread-remind")
        .label(label)
        .icon(Icon::default().path(AppIcon::Bell.path()))
        .outline()
        .small()
        .rounded_full()
        .h(px(26.))
        .when(set.is_some(), |el| el.border_color(p.amber))
        .tooltip("Get a notification about this thread later")
        .dropdown_menu(move |menu, _, cx| {
            let menu = reminders::choices(hn_cache::now(), &jiff::tz::TimeZone::system()).into_iter().fold(menu, |menu, (label, at)| {
                let item = item.clone();
                menu.item(PopupMenuItem::new(label).on_click(move |_, window, cx| {
                    let said = reminders::set(&item, at, cx);
                    window.push_notification(said, cx);
                }))
            });
            if reminders::get(id, cx).is_none() {
                return menu;
            }
            menu.separator().item(PopupMenuItem::new("Cancel the reminder").icon(Icon::default().path(AppIcon::Close.path())).on_click(move |_, window, cx| {
                reminders::cancel(id, cx);
                window.push_notification("Reminder cancelled", cx);
            }))
        });
    Some(button.into_any_element())
}

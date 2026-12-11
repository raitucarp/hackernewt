//! Snooze @name ▸ in a story's right-click menu: the author's stories (and
//! comments, while muting hides comments) leave every feed for a day, three
//! days or a week, or until this evening, the weekend or Monday morning,
//! then come back by themselves. It is a mute with an end (see
//! `state::filters::expiry`), listed in Settings with the time it has left;
//! the message offers Undo.

use gpui_kit::component::Icon;
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::{App, Context, Window};

use crate::state::filters::{self, Kind, Which, expiry};
use crate::state::snooze;
use crate::ui::icons::AppIcon;

const DAY: i64 = 86_400;

/// Snooze `name` for `secs`, offering Undo.
fn snooze_for(name: &str, secs: i64, phrase: &str, window: &mut Window, cx: &mut App) {
    let Some(said) = expiry::add_for(Kind::Person, name, secs, phrase, cx) else { return };
    let gone = name.to_string();
    crate::ui::undo::offer(said, move |_, cx| filters::remove(Which::Mute, Kind::Person, &gone, cx), window, cx);
}

/// Add the submenu for `name`, unless they're muted already.
pub fn add(menu: PopupMenu, name: &str, window: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
    if name.is_empty() || filters::lists(cx).mute.people.iter().any(|p| p.eq_ignore_ascii_case(name)) {
        return menu;
    }
    let name = name.to_string();
    let label = format!("Snooze @{name}");
    menu.submenu_with_icon(Some(Icon::default().path(AppIcon::Bell.path())), label, window, cx, move |menu, _, _| {
        let menu = snooze::SPANS.iter().fold(menu, |menu, (days, label)| {
            let (days, name) = (*days, name.clone());
            menu.item(PopupMenuItem::new(*label).on_click(move |_, window, cx: &mut App| snooze_for(&name, days * DAY, &snooze::phrase(days), window, cx)))
        });
        let now = hn_cache::now();
        snooze::when::choices(&jiff::ZonedDateTime::now()).into_iter().fold(menu.separator(), |menu, (when, at)| {
            let name = name.clone();
            menu.item(PopupMenuItem::new(when.label()).on_click(move |_, window, cx: &mut App| snooze_for(&name, at - now, when.phrase(), window, cx)))
        })
    })
}

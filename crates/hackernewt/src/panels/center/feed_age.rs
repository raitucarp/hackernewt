//! Story age: a feed can leave out stories older than a few hours or days,
//! chosen in its header and remembered for that feed alone (Best might want
//! the past week, New needs nothing). The selected story stays, like with
//! the minimum points.

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, px};
use hn_api::{Item, StoryList};

use super::feed::FeedView;
use crate::state::{AppState, prefs};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;

/// The limits offered, in hours; 0 shows stories of any age.
const CHOICES: [i64; 5] = [0, 6, 24, 72, 168];

/// The most hours old a story may be to show in `list` (0: any age).
pub(super) fn limit(list: StoryList, cx: &App) -> i64 {
    prefs::get(cx).max_age.get(&list).copied().unwrap_or(0)
}

/// Whether `item` is older than `hours` at `now` (never, with no limit).
fn too_old(item: &Item, hours: i64, now: i64) -> bool {
    hours > 0 && now - item.time > hours * 3600
}

/// Whether `item` is older than this feed allows and left out.
pub(super) fn older(view: &FeedView, item: &Item, cx: &App) -> bool {
    too_old(item, limit(view.kind, cx), hn_cache::now()) && view.selected != Some(item.id)
}

/// "6 hours", "a day", "3 days" or "a week", for "older than …".
pub(super) fn span(hours: i64) -> String {
    match hours {
        24 => "a day".to_string(),
        168 => "a week".to_string(),
        h if h % 24 == 0 => format!("{} days", h / 24),
        h => format!("{h} hours"),
    }
}

/// "Any age", "Past 6 hours", "Past day", "Past 3 days" or "Past week".
fn label(hours: i64) -> String {
    match hours {
        0 => "Any age".to_string(),
        24 => "Past day".to_string(),
        168 => "Past week".to_string(),
        h if h % 24 == 0 => format!("Past {} days", h / 24),
        h => format!("Past {h} hours"),
    }
}

/// The header control: the limit now, and a menu to change it.
pub(super) fn switch(feed: &Entity<FeedView>, p: &Palette, cx: &App) -> AnyElement {
    let view = feed.read(cx);
    let list = view.kind;
    let now = limit(list, cx);
    let store = AppState::items(cx).read(cx);
    let hidden = view.page_ids().iter().filter(|id| store.get(**id).is_some_and(|item| older(view, item, cx))).count();
    let text = match hidden {
        0 => label(now),
        n => format!("{} · {n} hidden", label(now)),
    };
    Button::new("feed-max-age")
        .label(text)
        .icon(Icon::default().path(AppIcon::Clock.path()))
        .outline()
        .small()
        .rounded_full()
        .h(px(26.))
        .when(now > 0, |el| el.border_color(p.ember))
        .tooltip(format!("Leave out stories older than a few hours or days, in {} only", list.label()))
        .dropdown_menu(move |menu, _, cx| {
            let now = limit(list, cx);
            CHOICES.iter().fold(menu, |menu, &hours| {
                menu.item(PopupMenuItem::new(label(hours)).checked(hours == now).on_click(move |_, _, cx| {
                    prefs::update(cx, |prefs| {
                        if hours == 0 {
                            prefs.max_age.remove(&list);
                        } else {
                            prefs.max_age.insert(list, hours);
                        }
                    })
                }))
            })
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_say_the_limit() {
        let labels: Vec<String> = CHOICES.iter().map(|h| label(*h)).collect();
        assert_eq!(labels, ["Any age", "Past 6 hours", "Past day", "Past 3 days", "Past week"]);
    }

    #[test]
    fn only_a_limit_leaves_stories_out() {
        let story = Item { time: 1_000, ..Item::default() };
        assert!(!too_old(&story, 0, 1_000 + 30 * 86_400));
        assert!(!too_old(&story, 6, 1_000 + 6 * 3600));
        assert!(too_old(&story, 6, 1_000 + 6 * 3600 + 1));
    }
}

//! Minimum points: a feed can leave out stories under a number of points,
//! chosen in its header and remembered for that feed alone (New might want
//! none, Top a hundred). The selected story stays, like with Hide read.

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

/// The thresholds offered; 0 shows every story.
const CHOICES: [i64; 6] = [0, 10, 50, 100, 250, 500];

/// The fewest points a story needs to show in `list` (0: any).
pub(super) fn floor(list: StoryList, cx: &App) -> i64 {
    prefs::get(cx).min_points.get(&list).copied().unwrap_or(0)
}

/// Whether `item` is under this feed's minimum and left out.
pub(super) fn below(view: &FeedView, item: &Item, cx: &App) -> bool {
    item.score < floor(view.kind, cx) && view.selected != Some(item.id)
}

fn label(points: i64) -> String {
    if points == 0 { "Any points".to_string() } else { format!("{points}+ points") }
}

/// The header control: the minimum now, and a menu to change it.
pub(super) fn switch(feed: &Entity<FeedView>, p: &Palette, cx: &App) -> AnyElement {
    let view = feed.read(cx);
    let list = view.kind;
    let now = floor(list, cx);
    let store = AppState::items(cx).read(cx);
    let hidden = view.page_ids().iter().filter(|id| store.get(**id).is_some_and(|item| below(view, item, cx))).count();
    let text = match hidden {
        0 => label(now),
        n => format!("{} · {n} hidden", label(now)),
    };
    Button::new("feed-min-points")
        .label(text)
        .icon(Icon::default().path(AppIcon::Trend.path()))
        .outline()
        .small()
        .rounded_full()
        .h(px(26.))
        .when(now > 0, |el| el.border_color(p.ember))
        .tooltip(format!("Leave out stories under a number of points, in {} only", list.label()))
        .dropdown_menu(move |menu, _, cx| {
            let now = floor(list, cx);
            CHOICES.iter().fold(menu, |menu, &points| {
                menu.item(PopupMenuItem::new(label(points)).checked(points == now).on_click(move |_, _, cx| {
                    prefs::update(cx, |prefs| {
                        if points == 0 {
                            prefs.min_points.remove(&list);
                        } else {
                            prefs.min_points.insert(list, points);
                        }
                    })
                }))
            })
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    #[test]
    fn labels_say_the_minimum() {
        assert_eq!(super::label(0), "Any points");
        assert_eq!(super::label(100), "100+ points");
    }
}

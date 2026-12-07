//! Navigation rows: icon tile and label. The active feed gets a tinted row
//! and an accent icon; nothing else competes for attention.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, div, px};
use hn_api::StoryList;

use super::LeftPanel;
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};

fn icon(list: StoryList) -> AppIcon {
    match list {
        StoryList::Top => AppIcon::NavTop,
        StoryList::New => AppIcon::NavNew,
        StoryList::Best => AppIcon::NavBest,
        StoryList::Ask => AppIcon::NavAsk,
        StoryList::Show => AppIcon::NavShow,
        StoryList::Job => AppIcon::NavJobs,
    }
}

fn hint(list: StoryList) -> &'static str {
    match list {
        StoryList::Top => "Trending now",
        StoryList::New => "Fresh off the press",
        StoryList::Best => "All-time favourites",
        StoryList::Ask => "Questions to the community",
        StoryList::Show => "Things people built",
        StoryList::Job => "YC companies hiring",
    }
}

pub fn item(list: StoryList, active: Option<StoryList>, hovered: Option<StoryList>, p: &Palette, cx: &mut Context<LeftPanel>) -> AnyElement {
    let is_active = Some(list) == active;
    let is_hovered = hovered == Some(list);
    let label: SharedString = list.label().into();
    let label_el = div().text_color(if is_active || is_hovered { p.text } else { p.muted }).child(label);
    let icon_color = if is_active || is_hovered { p.ember } else { p.muted };
    div()
        .id(SharedString::from(format!("nav-{}", list.key())))
        .relative()
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(12.))
        .py(px(9.))
        .rounded(px(12.))
        .cursor_pointer()
        .when(is_active, |el| el.bg(gradient::accent_soft(p, 90., 0.14)))
        .when(!is_active, |el| el.hover(|el| el.bg(p.surface_hover)))
        .on_hover(cx.listener(move |this, hovering: &bool, _, cx| {
            this.set_hovered(hovering.then_some(list), cx);
        }))
        .on_click(move |_, _, cx| AppState::go(Route::Feed(list), cx))
        .child(
            div()
                .size(px(32.))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded(px(10.))
                .bg(if is_active { gradient::accent_soft(p, 135., 0.22) } else { p.surface_sunken.into() })
                .child(glyph(icon(list), 17., icon_color)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(label_el))
                .child(div().text_xs().text_color(p.subtle).truncate().child(hint(list))),
        )
        .into_any_element()
}

/// A page row under the feeds (Saved, Inbox).
pub struct Page {
    pub id: &'static str,
    pub label: &'static str,
    pub hint: String,
    pub icon: AppIcon,
    /// Drawn instead of `icon` while the page is open.
    pub active_icon: AppIcon,
    pub route: Route,
    /// A count in an accent badge; 0 shows none.
    pub badge: usize,
}

pub fn page(page: Page, active: bool, p: &Palette) -> AnyElement {
    let Page { id, label, hint, icon, active_icon, route, badge } = page;
    div()
        .id(id)
        .group(id)
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(12.))
        .py(px(9.))
        .rounded(px(12.))
        .cursor_pointer()
        .when(active, |el| el.bg(gradient::accent_soft(p, 90., 0.14)))
        .when(!active, |el| el.hover(|el| el.bg(p.surface_hover)))
        .on_click(move |_, _, cx| AppState::go(route.clone(), cx))
        .child(
            div()
                .size(px(32.))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded(px(10.))
                .bg(if active { gradient::accent_soft(p, 135., 0.22) } else { p.surface_sunken.into() })
                .child(glyph(if active { active_icon } else { icon }, 17., if active { p.ember } else { p.muted })),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .min_w_0()
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(if active { p.text } else { p.muted })
                        .group_hover(id, |el| el.text_color(p.text))
                        .child(label),
                )
                .child(div().text_xs().text_color(p.subtle).truncate().child(hint)),
        )
        .when(badge > 0, |el| {
            el.child(
                div()
                    .flex_none()
                    .px(px(7.))
                    .h(px(20.))
                    .flex()
                    .items_center()
                    .rounded_full()
                    .bg(gradient::accent(p, 90.))
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::BOLD)
                    .text_color(p.on_accent)
                    .child(if badge > 99 { "99+".to_string() } else { badge.to_string() }),
            )
        })
        .into_any_element()
}

/// The Saved row: every bookmark and collection.
pub fn saved(count: usize) -> Page {
    let hint = match count {
        0 => "Bookmarks and collections".to_string(),
        1 => "1 bookmark".to_string(),
        n => format!("{n} bookmarks"),
    };
    Page { id: "nav-saved", label: "Saved", hint, icon: AppIcon::Bookmark, active_icon: AppIcon::BookmarkFilled, route: Route::Saved(None), badge: 0 }
}

/// The Rising row, under the feeds.
pub fn rising() -> Page {
    Page { id: "nav-rising", label: "Rising", hint: "Climbing fastest right now".into(), icon: AppIcon::Trend, active_icon: AppIcon::Trend, route: Route::Rising, badge: 0 }
}

/// The Following row: recent posts by the people you follow.
pub fn following(count: usize, unseen: usize) -> Page {
    let hint = match (count, unseen) {
        (_, 1) => "1 new post".to_string(),
        (_, n) if n > 1 => format!("{n} new posts"),
        (0, _) => "People you follow".to_string(),
        (1, _) => "1 person".to_string(),
        (n, _) => format!("{n} people"),
    };
    Page { id: "nav-following", label: "Following", hint, icon: AppIcon::Users, active_icon: AppIcon::UserCheck, route: Route::Following, badge: unseen }
}

/// The Inbox row: replies to the watched user, with the unread count.
pub fn inbox(name: Option<&str>, unread: usize) -> Page {
    let hint = match (name, unread) {
        (None, _) => "Replies to you".to_string(),
        (Some(_), 1) => "1 new reply".to_string(),
        (Some(_), n) if n > 1 => format!("{n} new replies"),
        (Some(name), _) => format!("Replies to @{name}"),
    };
    Page { id: "nav-inbox", label: "Inbox", hint, icon: AppIcon::Inbox, active_icon: AppIcon::Inbox, route: Route::Inbox, badge: unread }
}

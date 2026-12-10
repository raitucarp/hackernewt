//! Navigation rows: icon tile and label. The active feed gets a tinted row
//! and an accent icon; nothing else competes for attention.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, div, px};
use hn_api::StoryList;

use super::LeftPanel;
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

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
    let id = SharedString::from(format!("nav-{}", list.key()));
    div()
        .id(id.clone())
        .group(id.clone())
        .relative()
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(12.))
        .py(px(9.))
        .rounded(px(12.))
        .cursor_pointer()
        .reach(list.label(), p)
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
        .child(div().flex_1())
        .children(keys(&Route::Feed(list)).map(|k| kbd(k, id, p)))
        .into_any_element()
}

/// The key that opens `route` from anywhere, if it has one.
fn keys(route: &Route) -> Option<&'static str> {
    Some(match route {
        Route::Feed(StoryList::Top) => "1",
        Route::Feed(StoryList::New) => "2",
        Route::Feed(StoryList::Best) => "3",
        Route::Feed(StoryList::Ask) => "4",
        Route::Feed(StoryList::Show) => "5",
        Route::Feed(StoryList::Job) => "6",
        Route::Rising => "7",
        Route::Watching => "8",
        Route::History if cfg!(target_os = "macos") => "⌘Y",
        Route::History => "Ctrl+H",
        _ => return None,
    })
}

/// A key hint that shows while the row is hovered.
fn kbd(text: &'static str, group: SharedString, p: &Palette) -> gpui_kit::Div {
    div()
        .flex_none()
        .invisible()
        .group_hover(group, |el| el.visible())
        .px(px(6.))
        .h(px(20.))
        .flex()
        .items_center()
        .rounded(px(5.))
        .border_1()
        .border_color(p.border)
        .text_xs()
        .text_color(p.subtle)
        .child(text)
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
    let route_keys = route.clone();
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
        .reach(page.label, p)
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
        .when(badge == 0, |el| el.children(keys(&route_keys).map(|k| kbd(k, id.into(), p))))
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

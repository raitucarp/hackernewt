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

/// The Saved row, under the feeds: every bookmark and collection.
pub fn saved(active: bool, count: usize, p: &Palette) -> AnyElement {
    let hint = match count {
        0 => "Bookmarks and collections".to_string(),
        1 => "1 bookmark".to_string(),
        n => format!("{n} bookmarks"),
    };
    div()
        .id("nav-saved")
        .group("nav-saved")
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(12.))
        .py(px(9.))
        .rounded(px(12.))
        .cursor_pointer()
        .when(active, |el| el.bg(gradient::accent_soft(p, 90., 0.14)))
        .when(!active, |el| el.hover(|el| el.bg(p.surface_hover)))
        .on_click(|_, _, cx| AppState::go(Route::Saved(None), cx))
        .child(
            div()
                .size(px(32.))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded(px(10.))
                .bg(if active { gradient::accent_soft(p, 135., 0.22) } else { p.surface_sunken.into() })
                .child(glyph(if active { AppIcon::BookmarkFilled } else { AppIcon::Bookmark }, 17., if active { p.ember } else { p.muted })),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(if active { p.text } else { p.muted })
                        .group_hover("nav-saved", |el| el.text_color(p.text))
                        .child("Saved"),
                )
                .child(div().text_xs().text_color(p.subtle).truncate().child(hint)),
        )
        .into_any_element()
}

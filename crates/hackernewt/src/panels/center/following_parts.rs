//! The pieces of the Following page that hold no state: a person's chip,
//! the page shown before you follow anyone, and the reply count over a post.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px};

use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::avatar::face;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;
use crate::ui::reach::Reach as _;

pub fn chip(id: String, label: SharedString, face_of: Option<&str>, new: usize, active: bool, p: &Palette, cx: &mut gpui_kit::App) -> gpui_kit::Stateful<gpui_kit::Div> {
    div()
        .id(SharedString::from(id))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .pl(px(if face_of.is_some() { 4. } else { 12. }))
        .pr(px(12.))
        .h(px(30.))
        .rounded_full()
        .text_sm()
        .cursor_pointer()
        .reach(label.clone(), p)
        .border_1()
        .map(|el| {
            if active {
                el.bg(gradient::with_alpha(p.ember, 0.12)).border_color(p.ember).text_color(p.text)
            } else {
                el.border_color(p.border).text_color(p.muted).hover(|el| el.bg(p.surface_hover))
            }
        })
        .when_some(face_of, |el, name| el.child(face(&name.to_string().into(), 22., cx)))
        .child(label)
        .when(new > 0, |el| {
            el.child(
                div()
                    .px(px(6.))
                    .h(px(18.))
                    .flex()
                    .items_center()
                    .rounded_full()
                    .bg(gradient::accent(p, 90.))
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::BOLD)
                    .text_color(p.on_accent)
                    .child(format!("+{new}")),
            )
        })
}

pub fn empty(p: &Palette) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.))
        .py(px(72.))
        .px(px(24.))
        .child(div().size(px(56.)).flex().items_center().justify_center().rounded(px(16.)).bg(gradient::with_alpha(p.ember, 0.12)).child(glyph(AppIcon::UserPlus, 26., p.ember)))
        .child(div().text_lg().font_weight(gpui_kit::FontWeight::BOLD).text_color(p.text).child("You don't follow anyone yet"))
        .child(
            div()
                .max_w(px(460.))
                .text_sm()
                .text_color(p.muted)
                .text_center()
                .child("Open someone's profile and click Follow, or right-click a post and choose Follow author. Their newest stories and comments collect here."),
        )
        .child(pill("following-browse", "Browse Profile Updates", AppIcon::Users, false, p).on_click(|_, _, cx| AppState::go(Route::Profiles, cx)))
        .into_any_element()
}

/// Over a post with replies: how many, and when the latest came in;
/// tinted while that was under an hour ago. For a story you've read, how
/// many came since.
pub(super) fn replies(item: &hn_api::Item, p: &Palette, cx: &App) -> Option<AnyElement> {
    use crate::util::format::{compact, noun};
    let total = if item.title.is_some() { item.descendants.max(0) as usize } else { item.kids.len() };
    if total == 0 {
        return None;
    }
    // Ids grow with time: the largest direct reply is the newest one.
    let latest = item.kids.iter().max().and_then(|id| AppState::items(cx).read(cx).get(*id)).map(|kid| kid.time);
    let fresh = crate::state::reading::mark(item.id, cx).map_or(0, |m| m.new_since(u32::try_from(total).unwrap_or(u32::MAX)));
    let hot = latest.is_some_and(|at| hn_cache::now() - at < 3600);
    let mut text = format!("{} {}", compact(total as i64), noun(total, "reply", "replies"));
    if let Some(at) = latest {
        text.push_str(&format!(" · latest {}", crate::util::time::ago_phrase(at)));
    }
    if fresh > 0 {
        text.push_str(&format!(" · {fresh} new since you read it"));
    }
    let color = if hot || fresh > 0 { p.ember } else { p.muted };
    Some(div().flex().items_center().gap(px(8.)).px(px(6.)).text_xs().text_color(color).child(glyph(AppIcon::Comment, 13., color)).child(text).into_any_element())
}

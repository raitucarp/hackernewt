//! "Profile Updates": profiles changed right now (`/v0/updates/profiles`).
//! A titled header with the count and live state (clicking it opens every
//! profile as cards in the center), then one row of
//! overlapping avatars. The row never wraps: faces past the panel's edge
//! are clipped. New arrivals fade in.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{Animation, AnimationExt as _, Context, Render, SharedString, Subscription, Window, div, ease_out_quint, px};

use crate::state::batch::on_media;
use crate::state::{AppState, LiveEvent, Route};
use crate::theme::{Palette, gradient};
use crate::ui::avatar::UserAvatar;
use crate::ui::icons::AppIcon;
use crate::ui::live_dot::live_dot;
use crate::ui::offline_note;
use crate::ui::panel_header::PanelHeader;

/// More than fit on the widest panel; the rest are clipped anyway.
const MAX_SHOWN: usize = 24;
const SIZE: f32 = 38.;
const OVERLAP: f32 = 9.;
/// Header plus one row of faces; the right column starts at this height.
pub const HEIGHT: f32 = 96.;

pub struct ProfilesStrip {
    _live: [Subscription; 3],
}

impl ProfilesStrip {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let live = AppState::live(cx);
        let [users, _previews] = on_media(cx);
        Self {
            _live: [
                cx.observe(&live, |_, _, cx| cx.notify()),
                cx.subscribe(&live, |_, _, event: &LiveEvent, cx| {
                    if matches!(event, LiveEvent::Profiles) {
                        cx.notify();
                    }
                }),
                users,
            ],
        }
    }
}

impl Render for ProfilesStrip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let live = AppState::live(cx).read(cx);
        let (names, status) = (live.profiles.clone(), live.profiles_status);
        let faces = names.iter().take(MAX_SHOWN).map(|name| {
            div()
                .flex_none()
                .ml(px(-OVERLAP))
                .child(UserAvatar::new("strip", name.clone()).size(SIZE).ring())
                .with_animation(SharedString::from(format!("strip-in-{name}")), Animation::new(Duration::from_millis(520)).with_easing(ease_out_quint()), |el, t| {
                    el.opacity(t).mt(px(4. * (1. - t)))
                })
                .into_any_element()
        });
        let header = PanelHeader::new(AppIcon::Users, "Profile Updates")
            .opens(Route::Profiles)
            .trailing(div().text_xs().text_color(p.subtle).child(format!("{} now", names.len())))
            .trailing(live_dot("profiles-live", status, &p));
        div().size_full().flex().flex_col().overflow_hidden().rounded(px(18.)).bg(gradient::panel(&p, 160.)).border_1().border_color(p.hairline).child(header).child(
            div()
                .flex()
                .flex_none()
                .flex_nowrap()
                .items_center()
                .overflow_hidden()
                .h(px(SIZE + 8.))
                .px(px(14.))
                .pl(px(14. + OVERLAP))
                .children(faces)
                .when(names.is_empty(), |el| {
                    el.pl(px(14.)).child(div().text_xs().text_color(p.muted).child(offline_note::waiting(status, "Waiting for activity…", "People who post")))
                }),
        )
    }
}

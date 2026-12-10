//! A user's DiceBear avatar: hover for a profile card, click for the profile.

use gpui_kit::prelude::*;
use gpui_kit::{App, ElementId, ObjectFit, SharedString, Window, div, img, px};

use crate::state::{AppState, Route, prefs};
use crate::theme::{Palette, gradient};
use crate::ui::reach::Reach as _;
use crate::ui::user_name::with_card;

#[derive(IntoElement)]
pub struct UserAvatar {
    id: ElementId,
    name: SharedString,
    size: f32,
    ring: bool,
}

impl UserAvatar {
    /// `key` disambiguates the same user shown several times in one list.
    pub fn new(key: impl std::fmt::Display, name: impl Into<SharedString>) -> Self {
        let name = name.into();
        Self { id: ElementId::Name(format!("avatar-{key}-{name}").into()), name, size: 40., ring: false }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Outline in the surface colour, for overlapping stacks.
    pub fn ring(mut self) -> Self {
        self.ring = true;
        self
    }
}

/// The round face alone (also used by the profile header).
pub fn face(name: &SharedString, size: f32, cx: &mut App) -> gpui_kit::Div {
    let users = AppState::users(cx);
    users.update(cx, |store, cx| store.ensure_avatar(name, cx));
    let path = if prefs::get(cx).avatars { users.read(cx).avatar(name) } else { None };
    let p = Palette::get(cx);
    let initial: String = name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded_full()
        .overflow_hidden()
        .bg(gradient::accent_soft(p, 135., 0.45))
        .text_color(p.on_accent)
        .text_size(px(size * 0.42))
        .font_weight(gpui_kit::FontWeight::BOLD)
        .child(match path {
            Some(path) => img(path).size_full().rounded_full().object_fit(ObjectFit::Cover).into_any_element(),
            None => initial.into_any_element(),
        })
}

impl RenderOnce for UserAvatar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = *Palette::get(cx);
        // People you follow get an accent ring wherever their face shows.
        let edge = if crate::state::follows::follows(&self.name, cx) {
            Some(p.ember)
        } else {
            self.ring.then_some(p.surface)
        };
        let name = self.name.clone();
        let trigger = face(&self.name, self.size, cx)
            .id(self.id.clone())
            .cursor_pointer()
            .reach(format!("{}, open profile", self.name), &p)
            .focus_visible(move |style| style.shadow(crate::ui::reach::outer_ring(p.ember)))
            .when_some(edge, |el, color| el.border_2().border_color(color))
            .hover(|el| el.opacity(0.88))
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                AppState::go(Route::User(name.to_string()), cx);
            });
        with_card(self.id, self.name, gpui_kit::Anchor::TopCenter, trigger)
    }
}

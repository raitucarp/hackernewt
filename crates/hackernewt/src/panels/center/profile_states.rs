//! What a profile shows when there are no cards to show: no such user, no
//! posts yet, or only deleted ones; and "Show more" under the cards once
//! they have more posts than are shown.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};
use hn_api::{Item, User};

use super::profile::ProfileView;
use crate::state::AppState;
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum State {
    /// Still being fetched.
    Loading,
    /// Hacker News has no user by that name.
    NoSuchUser,
    /// They've never posted.
    NoPosts,
    /// Every post in reach was deleted or flagged.
    AllGone,
    /// Cards to show.
    Shown,
}

impl State {
    pub(super) fn of(name: &str, user: Option<&User>, loaded: &[Item], limit: usize, cx: &gpui_kit::App) -> Self {
        let Some(user) = user else {
            return if AppState::users(cx).read(cx).missing(name) { State::NoSuchUser } else { State::Loading };
        };
        let wanted = user.submitted.len().min(limit);
        match (wanted, loaded.iter().any(Item::is_visible)) {
            (0, _) => State::NoPosts,
            (_, true) => State::Shown,
            (n, false) if loaded.len() >= n => State::AllGone,
            _ => State::Loading,
        }
    }
}

/// A centered note for the states without cards.
pub(super) fn note(state: &State, name: &str, p: &Palette, cx: &mut Context<ProfileView>) -> Option<AnyElement> {
    let (icon, title, body) = match state {
        State::NoSuchUser => (AppIcon::User, format!("No user named {name}"), "Hacker News has no account by this name. It may have been mistyped, or deleted."),
        State::NoPosts => (AppIcon::Comment, "No activity yet".to_string(), "They haven't posted a story or a comment."),
        State::AllGone => (AppIcon::Eye, "Nothing to show".to_string(), "Their recent posts were deleted or flagged."),
        State::Loading | State::Shown => return None,
    };
    let retry = (*state == State::NoSuchUser).then(|| {
        let name = name.to_string();
        pill("profile-retry", "Try again", AppIcon::Refresh, false, p).on_click(move |_, _, cx| AppState::users(cx).update(cx, |store, cx| store.retry(&name, cx)))
    });
    let more =
        (*state == State::AllGone).then(|| pill("profile-more-gone", "Look further back", AppIcon::Clock, false, p).on_click(cx.listener(|this, _, _, cx| this.show_more(cx))));
    Some(
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.))
            .py(px(40.))
            .child(glyph(icon, 24., p.muted))
            .child(div().text_base().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(title))
            .child(div().text_sm().text_color(p.muted).child(body))
            .children(retry)
            .children(more)
            .into_any_element(),
    )
}

/// "Show more" under the cards, while they have older posts.
pub(super) fn more(state: &State, user: Option<&User>, limit: usize, p: &Palette, cx: &mut Context<ProfileView>) -> Option<AnyElement> {
    let left = user?.submitted.len().saturating_sub(limit);
    (*state == State::Shown && left > 0).then(|| {
        div()
            .flex()
            .justify_center()
            .pb(px(24.))
            .child(pill("profile-more", "Show more", AppIcon::Plus, false, p).on_click(cx.listener(|this, _, _, cx| this.show_more(cx))))
            .into_any_element()
    })
}

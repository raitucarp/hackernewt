//! A username that behaves like the avatar beside it: hover for the
//! profile card, click for the profile. Every name drawn in the app goes
//! through here, so a name never looks clickable in one place and inert in
//! another.

use std::time::Duration;

use gpui_kit::component::hover_card::HoverCard;
use gpui_kit::prelude::*;
use gpui_kit::{Anchor, AnyElement, App, ElementId, FontWeight, Hsla, SharedString, Window, div, px};

use crate::state::{AppState, Route};
use crate::theme::Palette;
use crate::ui::reach::Reach as _;
use crate::ui::user_card::UserCard;

/// Wrap `trigger` so hovering it shows `name`'s profile card, hanging
/// from `anchor`: centred under a face, from the left edge of a name.
pub fn with_card(id: ElementId, name: SharedString, anchor: Anchor, trigger: impl IntoElement + 'static) -> AnyElement {
    let card = name.clone();
    HoverCard::new(id)
        .anchor(anchor)
        .open_delay(Duration::from_millis(380))
        .close_delay(Duration::from_millis(160))
        .trigger(trigger)
        .on_open_change(move |open, _, cx| {
            if *open {
                AppState::users(cx).update(cx, |store, cx| store.ensure_user(&name, cx));
            }
        })
        .content(move |_, _, _| UserCard::new(card.clone()))
        .into_any_element()
}

#[derive(IntoElement)]
pub struct UserName {
    id: ElementId,
    name: SharedString,
    label: Option<SharedString>,
    color: Option<Hsla>,
    weight: Option<FontWeight>,
}

impl UserName {
    /// `key` tells apart the same person shown twice in one list.
    pub fn new(key: impl std::fmt::Display, name: impl Into<SharedString>) -> Self {
        let name = name.into();
        Self { id: ElementId::Name(format!("name-{key}-{name}").into()), name, label: None, color: None, weight: None }
    }

    /// Show `label` (such as "@name") instead of the bare name.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    pub fn weight(mut self, weight: FontWeight) -> Self {
        self.weight = Some(weight);
        self
    }
}

impl RenderOnce for UserName {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = *Palette::get(cx);
        let go = self.name.clone();
        let bare = self.label.is_none();
        let trigger = div()
            .id(self.id.clone())
            .flex_none()
            .cursor_pointer()
            // The "@name" beside a name opens the same profile: one stop is enough.
            .map(|el| if bare { el.reach(format!("{}, open profile", self.name), &p) } else { el })
            .text_color(self.color.unwrap_or(p.text))
            .when_some(self.weight, |el, w| el.font_weight(w))
            .hover(|el| el.underline())
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                AppState::go(Route::User(go.to_string()), cx);
            })
            .child(self.label.unwrap_or_else(|| self.name.clone()));
        // Beside the name itself; an "@name" label next to it would repeat it.
        let key: SharedString = format!("{:?}", self.id).into();
        let note = if bare { crate::ui::person_note::tag(&key, &self.name, &p, cx) } else { None };
        let named = with_card(self.id, self.name, Anchor::TopLeft, trigger);
        match note {
            Some(note) => div().flex().flex_none().items_center().gap(px(5.)).child(named).child(note).into_any_element(),
            None => named,
        }
    }
}

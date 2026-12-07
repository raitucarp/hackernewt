//! Profile badges: small, quiet chips for what an account has earned (see
//! [`rules`]). Each family has its own glyph and each tier a soft metal
//! tint, so a row of them reads at a glance without shouting.

pub mod rules;

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Hsla, SharedString, div, hsla, px};

use crate::state::AppState;
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use rules::{Badge, Family, Tier};

fn icon(badge: &Badge) -> AppIcon {
    match (badge.family, badge.name) {
        (Family::Tenure, "Newcomer") => AppIcon::Sprout,
        (Family::Tenure, _) => AppIcon::Shield,
        (Family::Karma, _) => AppIcon::Medal,
        (Family::Posts, _) => AppIcon::Quill,
        (Family::Activity, "Dormant") => AppIcon::Moon,
        (Family::Activity, _) => AppIcon::Flame,
    }
}

/// (ink, wash) for a tier: bronze, silver, gold and platinum, kept soft.
fn tint(badge: &Badge, p: &Palette) -> (Hsla, Hsla) {
    let (h, s) = match badge.tier {
        Tier::Bronze => (24., 0.45),
        Tier::Silver => (215., 0.14),
        Tier::Gold => (44., 0.62),
        Tier::Platinum => (268., 0.38),
        Tier::Status if badge.name == "Dormant" => (220., 0.06),
        Tier::Status if badge.family == Family::Tenure => (135., 0.32),
        Tier::Status => (158., 0.42),
    };
    let ink = if p.dark { hsla(h / 360., s, 0.72, 1.) } else { hsla(h / 360., s, 0.36, 1.) };
    let wash = if p.dark { hsla(h / 360., s, 0.6, 0.12) } else { hsla(h / 360., s, 0.45, 0.10) };
    (ink, wash)
}

fn chip(id: String, badge: Badge, p: &Palette) -> impl IntoElement {
    let (ink, wash) = tint(&badge, p);
    let hint = badge.hint;
    div()
        .id(SharedString::from(id))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .px(px(7.))
        .h(px(20.))
        .rounded_full()
        .bg(wash)
        .text_xs()
        .font_weight(gpui_kit::FontWeight::MEDIUM)
        .text_color(ink)
        .child(glyph(icon(&badge), 11., ink))
        .child(badge.name)
        .tooltip(move |window, cx| Tooltip::new(hint).build(window, cx))
}

/// `name`'s badges as a wrapping row, or nothing while the profile loads.
/// `scope` keeps element ids apart when one profile shows twice.
pub fn row(scope: &str, name: &str, p: &Palette, cx: &App) -> Option<Div> {
    let users = AppState::users(cx).read(cx);
    let earned = rules::earned(users.user(name)?, users.last_active(name), hn_cache::now());
    (!earned.is_empty()).then(|| div().flex().flex_wrap().gap(px(5.)).children(earned.into_iter().map(|badge| chip(format!("badge-{scope}-{name}-{}", badge.name), badge, p))))
}

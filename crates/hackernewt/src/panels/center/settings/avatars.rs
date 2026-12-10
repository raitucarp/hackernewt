//! Avatars: on/off, a live preview on real usernames, every DiceBear
//! style as a tile, that style's own parts (see `avatar_parts`), and the
//! options every style shares (see `avatar_params`).

use std::collections::HashMap;
use std::path::PathBuf;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, ObjectFit, Render, SharedString, Subscription, Window, div, img, px};
use hn_api::avatar::{AvatarSpec, STYLES};

use super::avatar_params;
use super::avatar_parts::AvatarParts;
use super::controls::{card, heading, row, switch};
use crate::state::{AppState, prefs};
use crate::theme::Palette;
use crate::ui::avatar::face;
use crate::ui::reach::Reach as _;

/// Seeds for the preview row.
const SAMPLES: [&str; 8] = ["pg", "dang", "patio11", "tptacek", "simonw", "jacquesm", "kens", "raitucarp"];
/// Seed for the style tiles.
const TILE_SEED: &str = "hackernewt";

pub struct AvatarForm {
    pub(super) colors: Entity<InputState>,
    pub(super) extra: Entity<InputState>,
    parts: Entity<AvatarParts>,
    /// One sample per style, downloaded when the tab is first shown.
    tiles: HashMap<&'static str, Option<PathBuf>>,
    _subs: Vec<Subscription>,
}

impl AvatarForm {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let spec = prefs::get(cx).avatar.clone();
        let colors = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("ffd5dc, c0aede, b6e3f4");
            s.set_value(spec.colors.join(", "), window, cx);
            s
        });
        let extra = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("eyes=variant01,variant02&mouthProbability=50");
            s.set_value(spec.extra.clone(), window, cx);
            s
        });
        let on_commit = |apply: fn(&mut AvatarSpec, String)| {
            move |_: &mut Self, input: &Entity<InputState>, event: &InputEvent, _: &mut Window, cx: &mut Context<Self>| {
                if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    let text = input.read(cx).value().to_string();
                    prefs::update(cx, |p| apply(&mut p.avatar, text));
                }
            }
        };
        let subs = vec![
            cx.subscribe_in(&colors, window, on_commit(|spec, text| spec.colors = parse_colors(&text))),
            cx.subscribe_in(&extra, window, on_commit(|spec, text| spec.extra = text.trim().to_string())),
        ];
        Self { colors, extra, parts: cx.new(|_| AvatarParts::new()), tiles: HashMap::new(), _subs: subs }
    }

    /// Put `spec` in effect and show it in the text fields.
    pub(super) fn set_spec(&mut self, spec: AvatarSpec, window: &mut Window, cx: &mut Context<Self>) {
        self.colors.update(cx, |s, cx| s.set_value(spec.colors.join(", "), window, cx));
        self.extra.update(cx, |s, cx| s.set_value(spec.extra.clone(), window, cx));
        prefs::update(cx, |p| p.avatar = spec);
    }

    fn tile_image(&mut self, style: &'static str, cx: &mut Context<Self>) -> Option<PathBuf> {
        if let Some(hit) = self.tiles.get(style) {
            return hit.clone();
        }
        self.tiles.insert(style, None);
        let spec = AvatarSpec { style: style.into(), ..AvatarSpec::default() };
        let task = AppState::hub(cx).avatar(TILE_SEED.into(), spec);
        cx.spawn(async move |this, cx| {
            let path = task.await;
            let _ = this.update(cx, |this, cx| {
                this.tiles.insert(style, path);
                cx.notify();
            });
        })
        .detach();
        None
    }

    fn tile(&mut self, style: &'static str, active: bool, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let image = self.tile_image(style, cx);
        div()
            .id(SharedString::from(format!("avatar-style-{style}")))
            .w(px(104.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(6.))
            .p(px(8.))
            .rounded(px(12.))
            .cursor_pointer()
            .reach(style, p)
            .border_1()
            .map(|el| {
                if active {
                    el.border_color(p.ember).bg(p.surface)
                } else {
                    el.border_color(p.hairline).hover(|el| el.bg(p.surface_hover))
                }
            })
            .on_click(move |_, _, cx| prefs::update(cx, |p| p.avatar.style = style.into()))
            .child(
                div()
                    .size(px(56.))
                    .rounded(px(12.))
                    .overflow_hidden()
                    .bg(p.surface_hover)
                    .when_some(image, |el, path| el.child(img(path).size_full().object_fit(ObjectFit::Contain))),
            )
            .child(div().text_xs().text_color(if active { p.text } else { p.muted }).truncate().child(style))
    }
}

/// "#ffd5dc, c0aede b6e3f4" → ["ffd5dc", "c0aede", "b6e3f4"].
pub(super) fn parse_colors(text: &str) -> Vec<String> {
    text.split([',', ' ', ';']).map(|c| c.trim().trim_start_matches('#').to_lowercase()).filter(|c| !c.is_empty()).collect()
}

impl Render for AvatarForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let prefs = prefs::get(cx).clone();
        let preview = div().flex().flex_wrap().gap(px(14.)).py(px(12.)).children(SAMPLES.iter().map(|name| {
            let name = SharedString::from(*name);
            div().flex().flex_col().items_center().gap(px(4.)).child(face(&name, 52., cx)).child(div().text_xs().text_color(p.subtle).child(format!("@{name}")))
        }));
        let styles: Vec<_> = STYLES.iter().map(|style| self.tile(style, *style == prefs.avatar.style, &p, cx).into_any_element()).collect();
        let on = prefs.avatars;
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(card(
                [row("Show avatars", "Off shows initials and downloads nothing.", switch("avatars-on", on, &p, move |cx| prefs::update(cx, |p| p.avatars = !on)), &p)
                    .into_any_element()],
                &p,
            ))
            .child(heading("Preview", &p))
            .child(preview)
            .child(heading("Style", &p))
            .child(div().flex().flex_wrap().gap(px(8.)).children(styles))
            .child(heading("Parts", &p))
            .child(self.parts.clone())
            .child(heading("Options", &p))
            .child(avatar_params::options(self, &prefs.avatar, &p, cx))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn colors_are_split_and_cleaned() {
        assert_eq!(super::parse_colors(" #FFD5DC, c0aede  b6e3f4;"), ["ffd5dc", "c0aede", "b6e3f4"]);
    }
}

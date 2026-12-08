//! Small rounded labels for tags, badges and metadata.

use gpui_kit::prelude::*;
use gpui_kit::{App, Hsla, SharedString, Window, div, px};

use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Ember,
    Amber,
    Rose,
    Lagoon,
    Violet,
    Neutral,
    /// Filled with the brand gradient.
    Accent,
}

#[derive(IntoElement)]
pub struct Chip {
    label: SharedString,
    tone: Tone,
    icon: Option<AppIcon>,
}

impl Chip {
    pub fn new(label: impl Into<SharedString>, tone: Tone) -> Self {
        Self { label: label.into(), tone, icon: None }
    }

    /// A small icon before the label.
    pub fn icon(mut self, icon: AppIcon) -> Self {
        self.icon = Some(icon);
        self
    }
}

fn tone_color(p: &Palette, tone: Tone) -> Hsla {
    match tone {
        Tone::Ember | Tone::Accent => p.ember,
        Tone::Amber => p.amber,
        Tone::Rose => p.rose,
        Tone::Lagoon => p.lagoon,
        Tone::Violet => p.violet,
        Tone::Neutral => p.muted,
    }
}

impl RenderOnce for Chip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = *Palette::get(cx);
        let color = tone_color(&p, self.tone);
        let (bg, fg) = match self.tone {
            Tone::Accent => (gradient::accent(&p, 90.), p.on_accent),
            Tone::Neutral => (p.surface_hover.into(), p.muted),
            _ => (gradient::with_alpha(color, if p.dark { 0.14 } else { 0.11 }).into(), color),
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.))
            .px(px(8.))
            .py(px(2.))
            .rounded_full()
            .bg(bg)
            .border_1()
            .border_color(gradient::with_alpha(color, if self.tone == Tone::Neutral { 0. } else { 0.18 }))
            .text_xs()
            .font_weight(gpui_kit::FontWeight::MEDIUM)
            .text_color(fg)
            .when_some(self.icon, |el, icon| el.child(glyph(icon, 11., fg)))
            .child(self.label)
    }
}

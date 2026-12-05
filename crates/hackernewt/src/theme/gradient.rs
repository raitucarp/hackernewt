//! Surface, accent and shadow helpers. Fills are flat on purpose: one
//! accent colour, no decorative gradients; only the window backdrop keeps a
//! faint vertical fade.

use gpui_kit::{Background, BoxShadow, Hsla, linear_color_stop, linear_gradient, point, px};

use super::palette::Palette;

pub fn with_alpha(mut color: Hsla, alpha: f32) -> Hsla {
    color.a = alpha;
    color
}

/// The accent fill used for active states and primary buttons: one solid
/// colour, not a gradient, so the accent reads as a signal, not decoration.
/// `_angle` is kept so call sites stay unchanged.
pub fn accent(p: &Palette, _angle: f32) -> Background {
    p.ember.into()
}

/// A translucent version of [`accent`] for selected rows and badges.
pub fn accent_soft(p: &Palette, _angle: f32, alpha: f32) -> Background {
    with_alpha(p.ember, alpha).into()
}

/// The window backdrop.
pub fn page(p: &Palette) -> Background {
    linear_gradient(170., linear_color_stop(p.bg_top, 0.), linear_color_stop(p.bg_bottom, 1.))
}

/// Panel and card surface: flat, so content carries the colour.
pub fn panel(p: &Palette, _angle: f32) -> Background {
    p.surface.into()
}

/// A soft radial glow: a blurred coloured shadow, used to paint "mesh" light
/// behind translucent panels.
pub fn glow(color: Hsla, alpha: f32, radius: f32) -> Vec<BoxShadow> {
    vec![BoxShadow { color: with_alpha(color, alpha), offset: point(px(0.), px(0.)), blur_radius: px(radius), spread_radius: px(radius * 0.35), inset: false }]
}

/// Elevation for floating cards (hover cards, dropdowns).
pub fn elevation(p: &Palette) -> Vec<BoxShadow> {
    let shade = if p.dark { 0.55 } else { 0.14 };
    vec![BoxShadow { color: with_alpha(gpui_kit::black(), shade), offset: point(px(0.), px(12.)), blur_radius: px(32.), spread_radius: px(-6.), inset: false }]
}

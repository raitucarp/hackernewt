//! Push the palette into GPUI Kit's theme tokens.

use gpui_kit::component::Theme;
use gpui_kit::component::scroll::ScrollbarMode;
use gpui_kit::px;

use super::gradient::with_alpha;
use super::palette::Palette;
use super::typography::Typography;

pub fn apply(theme: &mut Theme, p: &Palette, typography: &Typography) {
    theme.font_size = px(typography.size);
    theme.font_family = typography.family.clone();
    if !typography.mono.is_empty() {
        theme.mono_font_family = typography.mono.clone();
    }
    theme.radius = px(10.);
    theme.radius_lg = px(14.);

    theme.background = p.bg_bottom;
    theme.foreground = p.text;
    theme.muted = p.surface_sunken;
    theme.muted_foreground = p.muted;
    theme.border = p.border;
    theme.input = p.border;
    theme.ring = p.ember;
    theme.caret = p.ember;
    theme.selection = with_alpha(p.ember, 0.28);

    theme.primary = p.ember;
    theme.primary_hover = p.amber;
    theme.primary_active = p.rose;
    theme.primary_foreground = p.on_accent;
    theme.button_primary = p.ember;
    theme.button_primary_hover = p.amber;
    theme.button_primary_active = p.rose;
    theme.button_primary_foreground = p.on_accent;

    theme.accent = p.surface_hover;
    theme.accent_foreground = p.text;
    theme.secondary = p.surface_hover;
    theme.secondary_hover = with_alpha(p.ember, 0.12);
    theme.secondary_active = with_alpha(p.ember, 0.2);
    theme.secondary_foreground = p.text;

    theme.link = p.ember;
    theme.link_hover = p.amber;
    theme.link_active = p.rose;
    theme.popover = p.surface;
    theme.popover_foreground = p.text;
    theme.title_bar = p.bg_top;
    theme.title_bar_border = p.hairline;
    theme.list_hover = p.surface_hover;
    theme.list_active = with_alpha(p.ember, 0.12);
    theme.skeleton = p.surface_hover;
    // Always shown, so the thumb can be grabbed without scrolling first.
    theme.scrollbar_mode = ScrollbarMode::Always;
    theme.scrollbar = gpui_kit::transparent_black();
    theme.scrollbar_thumb = with_alpha(p.muted, 0.4);
    theme.scrollbar_thumb_hover = with_alpha(p.ember, 0.7);
}

//! Settings → Appearance → Accent colour: "Theme's own", then a swatch for
//! each accent (see `theme::accent`), in its shade for the theme on screen.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div, px, rgb};

use crate::theme::{self, Palette, accent};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::reach::Reach as _;

fn swatch(id: &str, name: &str, fill: gpui_kit::Hsla, picked: bool, p: &Palette, pick: impl Fn(&mut App) + 'static) -> AnyElement {
    let ring = div().size(px(30.)).rounded_full().flex().items_center().justify_center().border_2().border_color(if picked { p.text } else { gpui_kit::transparent_black() });
    let dot = div().size(px(22.)).rounded_full().bg(fill).flex().items_center().justify_center().when(picked, |el| el.child(glyph(AppIcon::Check, 12., p.on_accent)));
    div()
        .id(SharedString::from(id.to_string()))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.))
        .cursor_pointer()
        .reach(format!("{name} accent"), p)
        .on_click(move |_, _, cx| pick(cx))
        .child(ring.child(dot))
        .child(div().text_xs().text_color(if picked { p.text } else { p.muted }).child(name.to_string()))
        .into_any_element()
}

pub(super) fn row(p: &Palette, cx: &App) -> AnyElement {
    let picked = accent::picked(cx);
    let registry = theme::registry::ThemeRegistry::global(cx);
    let own = registry.resolve(Some(&theme::current(cx)), p.dark).palette.ember;
    let mut swatches = vec![swatch("accent-theme", "Theme's own", own, picked.is_none(), p, |cx| theme::set_accent(None, cx))];
    for (name, dark, light) in accent::SWATCHES {
        let fill = rgb(if p.dark { dark } else { light }).into();
        let id = format!("accent-{}", name.to_lowercase());
        swatches.push(swatch(&id, name, fill, picked.as_deref() == Some(name), p, move |cx| theme::set_accent(Some(name), cx)));
    }
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(div().text_xs().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.muted).child("ACCENT COLOUR"))
        .child(div().flex().flex_wrap().gap(px(14.)).children(swatches))
        .child(div().text_xs().text_color(p.subtle).child("Used for buttons, links and highlights in every theme, light or dark."))
        .into_any_element()
}

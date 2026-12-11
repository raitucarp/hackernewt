//! The theme gallery: light and dark by themselves (see `theme_auto`), a
//! live miniature of every theme, grouped by appearance, plus the user's
//! themes folder and its actions.

#[path = "accent.rs"]
mod accent;

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, div, linear_color_stop, linear_gradient, px, relative};

use super::SettingsView;
use crate::theme::registry::{ThemeEntry, ThemeRegistry};
use crate::theme::{self, Palette, gradient};
use crate::ui::chip::{Chip, Tone};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;
use crate::ui::reach::Reach as _;

fn bar(width: f32, height: f32, color: gpui_kit::Hsla) -> gpui_kit::Div {
    div().w(relative(width)).h(px(height)).rounded_full().bg(color)
}

/// A tiny mock of the app painted with `t`'s colours.
fn miniature(t: &Palette) -> impl IntoElement {
    div().h(px(96.)).p(px(10.)).rounded(px(10.)).overflow_hidden().bg(linear_gradient(165., linear_color_stop(t.bg_top, 0.), linear_color_stop(t.bg_bottom, 1.))).child(
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .p(px(8.))
            .rounded(px(8.))
            .bg(t.surface)
            .border_1()
            .border_color(t.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(div().size(px(14.)).rounded_full().bg(linear_gradient(135., linear_color_stop(t.amber, 0.), linear_color_stop(t.rose, 1.))))
                    .child(bar(0.45, 6., t.text)),
            )
            .child(bar(1., 5., gradient::with_alpha(t.muted, 0.7)))
            .child(bar(0.7, 5., gradient::with_alpha(t.subtle, 0.7)))
            .child(
                div()
                    .flex()
                    .gap(px(5.))
                    .child(div().w(px(42.)).h(px(12.)).rounded_full().bg(linear_gradient(90., linear_color_stop(t.amber, 0.), linear_color_stop(t.rose, 1.))))
                    .child(div().w(px(22.)).h(px(12.)).rounded_full().bg(gradient::with_alpha(t.lagoon, 0.35))),
            ),
    )
}

fn card(entry: &ThemeEntry, active: bool, p: &Palette) -> AnyElement {
    let name = entry.name.clone();
    let kind = if entry.palette.dark { "Dark" } else { "Light" };
    div()
        .id(SharedString::from(format!("theme-{name}")))
        .w(px(208.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(8.))
        .rounded(px(16.))
        .cursor_pointer()
        .reach(name.clone(), p)
        .border_2()
        .border_color(if active { p.ember } else { p.border })
        .bg(if active { gradient::accent_soft(p, 135., 0.1) } else { p.surface.into() })
        .when(!active, |el| el.hover(|el| el.border_color(gradient::with_alpha(p.ember, 0.5))))
        .on_click(move |_, _, cx| theme::select(&name, cx))
        .child(miniature(&entry.palette))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .px(px(4.))
                .child(div().flex_1().min_w_0().truncate().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(entry.name.clone()))
                .map(|el| {
                    if entry.user {
                        el.child(Chip::new("Custom", Tone::Violet))
                    } else {
                        el.child(div().text_xs().text_color(p.subtle).child(kind))
                    }
                })
                .when(active, |el| el.child(glyph(AppIcon::Check, 14., p.ember))),
        )
        .into_any_element()
}

fn group(title: &'static str, dark: bool, current: &str, p: &Palette, registry: &ThemeRegistry) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(div().text_xs().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.subtle).child(title))
        .child(div().flex().flex_wrap().gap(px(12.)).children(registry.themes.iter().filter(|t| t.palette.dark == dark).map(|t| card(t, t.name == current, p))))
        .into_any_element()
}

fn folder_row(view: &SettingsView, p: &Palette, cx: &mut Context<SettingsView>) -> AnyElement {
    let folder = ThemeRegistry::global(cx).folder.clone();
    let problems = ThemeRegistry::global(cx).problems.clone();
    let open = folder.clone();
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(14.))
        .rounded(px(14.))
        .bg(p.surface_sunken)
        .border_1()
        .border_color(p.hairline)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(glyph(AppIcon::Folder, 16., p.ember))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child("Your themes"))
                        .child(div().text_xs().text_color(p.muted).truncate().child(crate::demo::shown(&folder, cx))),
                )
                .child(pill("themes-open", "Open folder", AppIcon::Folder, false, p).on_click(move |_, _, cx| cx.open_with_system(&open)))
                .child(pill("themes-reload", "Reload", AppIcon::Refresh, false, p).on_click(cx.listener(|this, _, _, cx| {
                    theme::reload(cx);
                    let count = ThemeRegistry::global(cx).themes.iter().filter(|t| t.user).count();
                    this.notice = Some(format!("Reloaded · {count} custom {}", if count == 1 { "theme" } else { "themes" }).into());
                    cx.notify();
                })))
                .child(pill("themes-export", "New from current", AppIcon::Plus, true, p).on_click(cx.listener(|this, _, _, cx| {
                    this.notice = Some(match theme::export_current(cx) {
                        Some(path) => format!("Saved {} — edit it, then Reload", path.display()).into(),
                        None => "Could not write the theme file".into(),
                    });
                    cx.notify();
                }))),
        )
        .child(
            div().text_xs().text_color(p.muted).child(
                "Drop *.json theme files here; saving one applies it live. Each needs a name and an appearance (dark or light); any colour token you leave out is inherited.",
            ),
        )
        .when_some(view.notice.clone(), |el, notice| el.child(div().text_xs().text_color(p.live).child(notice)))
        .children(problems.into_iter().map(|problem| div().text_xs().text_color(p.rose).child(problem)))
        .into_any_element()
}

pub fn gallery(view: &SettingsView, cx: &mut Context<SettingsView>) -> AnyElement {
    let p = *Palette::get(cx);
    let current = theme::current(cx);
    let registry = ThemeRegistry::global(cx);
    let dark = group("DARK", true, &current, &p, registry);
    let light = group("LIGHT", false, &current, &p, registry);
    let auto = super::theme_auto::section(&p, cx);
    div().flex().flex_col().gap(px(18.)).child(auto).child(accent::row(&p, cx)).child(dark).child(light).child(folder_row(view, &p, cx)).into_any_element()
}

//! The options every DiceBear style shares, plus a raw query for anything
//! the Parts editor does not cover, with a link to that style's
//! documentation.

use gpui_kit::component::input::Input;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, div, px, rgb};
use hn_api::avatar::{AvatarSpec, Background};

use super::avatars::AvatarForm;
use super::controls::{card, row, segmented, stepper, switch};
use crate::state::prefs;
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;
use crate::ui::reach::Reach as _;
use crate::util::browser;

/// Named background palettes.
const PALETTES: [(&str, &[&str]); 5] = [
    ("Pastel", &["ffd5dc", "c0aede", "b6e3f4", "d1d4f9", "ffdfbf"]),
    ("Sunset", &["ff6b6b", "ff8e53", "ffb347", "f9d56e"]),
    ("Ocean", &["0b7285", "1098ad", "3bc9db", "63e6be"]),
    ("Forest", &["2b8a3e", "5c940d", "94d82d", "d8f5a2"]),
    ("Mono", &["212529", "495057", "adb5bd", "e9ecef"]),
];

fn edit(change: impl Fn(&mut AvatarSpec) + 'static) -> impl Fn(&mut App) + 'static {
    move |cx| prefs::update(cx, |p| change(&mut p.avatar))
}

fn swatches(colors: &[&str]) -> impl IntoElement {
    div().flex().children(colors.iter().map(|hex| {
        let value = u32::from_str_radix(hex, 16).unwrap_or(0);
        div().size(px(12.)).rounded_full().ml(px(-3.)).bg(rgb(value))
    }))
}

fn palette_presets(cx: &mut Context<AvatarForm>, p: &Palette) -> impl IntoElement {
    div().flex().flex_wrap().gap(px(6.)).children(PALETTES.iter().map(|(name, colors)| {
        div()
            .id(SharedString::from(format!("avatar-palette-{name}")))
            .flex()
            .items_center()
            .gap(px(6.))
            .pl(px(10.))
            .pr(px(8.))
            .h(px(26.))
            .rounded_full()
            .cursor_pointer()
            .reach(*name, p)
            .bg(p.surface)
            .border_1()
            .border_color(p.hairline)
            .hover(|el| el.bg(p.surface_hover))
            .text_xs()
            .text_color(p.muted)
            .on_click(cx.listener(move |this, _, window, cx| {
                let mut spec = prefs::get(cx).avatar.clone();
                spec.colors = colors.iter().map(|c| c.to_string()).collect();
                if spec.background == Background::None {
                    spec.background = Background::Solid;
                }
                this.set_spec(spec, window, cx);
            }))
            .child(swatches(colors))
            .child(*name)
    }))
}

pub fn options(form: &AvatarForm, spec: &AvatarSpec, p: &Palette, cx: &mut Context<AvatarForm>) -> AnyElement {
    let s = spec.clone();
    let docs = format!("https://www.dicebear.com/styles/{}/", s.style);
    let mut rows: Vec<AnyElement> = vec![
        row(
            "Background",
            "Behind the figure; transparent lets the theme show through.",
            segmented("avatar-bg", &[(Background::None, "None"), (Background::Solid, "Solid"), (Background::Gradient, "Gradient")], &s.background, p, |bg, cx| {
                edit(move |a| a.background = bg)(cx)
            }),
            p,
        )
        .into_any_element(),
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .py(px(10.))
            .child(row("Colours", "Hex values; one is picked per user. Empty uses the style's own. Enter to apply.", div().w(px(280.)).child(Input::new(&form.colors)), p))
            .child(palette_presets(cx, p))
            .into_any_element(),
    ];
    if s.background == Background::Gradient {
        let r = s.background_rotation;
        rows.push(
            row(
                "Gradient angle",
                "Direction of the gradient.",
                stepper("avatar-bgrot", format!("{r}°"), p, edit(move |a| a.background_rotation = (r + 345) % 360), edit(move |a| a.background_rotation = (r + 15) % 360)),
                p,
            )
            .into_any_element(),
        );
    }
    let (radius, scale, rotate, tx, ty, flip, clip) = (s.radius, s.scale, s.rotate, s.translate_x, s.translate_y, s.flip, s.clip);
    rows.extend([
        row(
            "Corner radius",
            "0 is a square, 50 a circle.",
            stepper("avatar-radius", format!("{radius}"), p, edit(move |a| a.radius = radius.saturating_sub(5)), edit(move |a| a.radius = (radius + 5).min(50))),
            p,
        )
        .into_any_element(),
        row(
            "Size",
            "How much of the square the figure fills.",
            stepper("avatar-scale", format!("{scale}%"), p, edit(move |a| a.scale = scale.saturating_sub(10)), edit(move |a| a.scale = (scale + 10).min(200))),
            p,
        )
        .into_any_element(),
        row(
            "Rotation",
            "Turn the figure.",
            stepper("avatar-rotate", format!("{rotate}°"), p, edit(move |a| a.rotate = (rotate + 345) % 360), edit(move |a| a.rotate = (rotate + 15) % 360)),
            p,
        )
        .into_any_element(),
        row(
            "Offset X",
            "Move left or right, in percent.",
            stepper("avatar-tx", format!("{tx}"), p, edit(move |a| a.translate_x = tx.saturating_sub(5).max(-100)), edit(move |a| a.translate_x = tx.saturating_add(5).min(100))),
            p,
        )
        .into_any_element(),
        row(
            "Offset Y",
            "Move up or down, in percent.",
            stepper("avatar-ty", format!("{ty}"), p, edit(move |a| a.translate_y = ty.saturating_sub(5).max(-100)), edit(move |a| a.translate_y = ty.saturating_add(5).min(100))),
            p,
        )
        .into_any_element(),
        row("Mirror", "Flip the figure horizontally.", switch("avatar-flip", flip, p, edit(move |a| a.flip = !flip)), p).into_any_element(),
        row("Clip", "Keep the figure inside the square.", switch("avatar-clip", clip, p, edit(move |a| a.clip = !clip)), p).into_any_element(),
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .py(px(10.))
            .child(row(
                "Advanced query",
                "Raw DiceBear options, applied last: name=value&other=a,b. Enter to apply.",
                pill("avatar-docs", "Style options", AppIcon::External, false, p).on_click(move |_, _, cx| browser::open(&docs, cx)),
                p,
            ))
            .child(Input::new(&form.extra))
            .into_any_element(),
    ]);
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(card(rows, p))
        .child(div().flex().child(
            pill("avatar-reset", "Reset avatar look", AppIcon::Refresh, false, p).on_click(cx.listener(|this, _, window, cx| this.set_spec(AvatarSpec::default(), window, cx))),
        ))
        .into_any_element()
}

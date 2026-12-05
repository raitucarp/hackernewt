//! Draws the Parts editor: a chip per part (eyes, hair, mouth…), a grid of
//! that part's variants as real avatars to allow or rule out, how often an
//! optional part appears, the style's own colours, and any other switches
//! or numbers the style offers.

use gpui_kit::component::input::Input;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Render, Window, div, px};
use hn_api::avatar_options::{OptValue, OptionKind, StyleOptions, label};

use super::avatar_parts::{AvatarParts, Schema, set, toggle_variant, variant_url};
use super::avatar_tiles::{chip, tile};
use super::controls::{card, row, stepper, switch};
use crate::state::prefs;
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

fn note(text: String, p: &Palette) -> Div {
    div().py(px(8.)).text_sm().text_color(p.muted).child(text)
}

fn chosen(opts: &StyleOptions, key: &str) -> Vec<String> {
    match opts.get(key) {
        Some(OptValue::List(list)) => list.clone(),
        _ => Vec::new(),
    }
}

fn number(opts: &StyleOptions, key: &str) -> Option<i64> {
    match opts.get(key) {
        Some(OptValue::Number(n)) => Some(*n),
        _ => None,
    }
}

/// − n + for an integer option, stepping by `step` within `min..=max`.
#[allow(clippy::too_many_arguments)]
fn number_row(style: &str, key: &str, title: String, hint: String, value: i64, bounds: (i64, i64, i64), unit: &str, p: &Palette) -> AnyElement {
    let (min, max, step) = bounds;
    let (s1, k1, s2, k2) = (style.to_string(), key.to_string(), style.to_string(), key.to_string());
    let down = move |cx: &mut App| set(cx, &s1, &k1, Some(OptValue::Number((value - step).max(min))));
    let up = move |cx: &mut App| set(cx, &s2, &k2, Some(OptValue::Number((value + step).min(max))));
    row(title, hint, stepper(format!("opt-{key}"), format!("{value}{unit}"), p, down, up), p).into_any_element()
}

impl Render for AvatarParts {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let spec = prefs::get(cx).avatar.clone();
        let style = spec.style.clone();
        let defs = match self.schema(&style, cx) {
            Schema::Loading => return note(format!("Loading the parts of {style}…"), &p).into_any_element(),
            Schema::Failed => {
                let retry = style.clone();
                let again = pill("parts-retry", "Try again", AppIcon::Refresh, false, &p).on_click(cx.listener(move |this, _, _, cx| {
                    this.retry(&retry);
                    cx.notify();
                }));
                return div().flex().items_center().gap(px(10.)).child(note(format!("Could not load the parts of {style}."), &p)).child(again).into_any_element();
            }
            Schema::Ready(defs) => defs,
        };
        if defs.is_empty() {
            return note(format!("{style} has no parts of its own to choose."), &p).into_any_element();
        }
        let opts = spec.options.get(&style).cloned().unwrap_or_default();
        let parts: Vec<(String, Vec<String>)> = defs
            .iter()
            .filter_map(|d| match &d.kind {
                OptionKind::Variants(v) => Some((d.key.clone(), v.clone())),
                _ => None,
            })
            .collect();
        let is_part = |key: &str| parts.iter().any(|(k, _)| k == key);
        let part = self.part.get(&style).filter(|k| is_part(k)).cloned().or_else(|| parts.first().map(|(k, _)| k.clone()));
        let mut body = div().flex().flex_col().gap(px(10.));

        if let Some(part) = part {
            let chips = parts.iter().map(|(key, _)| {
                let count = chosen(&opts, key).len();
                let text = if count > 0 { format!("{} · {count}", label(key)) } else { label(key) };
                let (s, k) = (style.clone(), key.clone());
                chip(format!("part-{key}"), text, *key == part, &p).on_click(cx.listener(move |this, _, _, cx| {
                    this.part.insert(s.clone(), k.clone());
                    cx.notify();
                }))
            });
            body = body.child(div().flex().flex_wrap().gap(px(6.)).children(chips));

            let variants = parts.iter().find(|(k, _)| *k == part).map(|(_, v)| v.clone()).unwrap_or_default();
            let allowed = chosen(&opts, &part);
            let optional = defs.iter().any(|d| d.key == format!("{part}Probability"));
            let (s, k) = (style.clone(), part.clone());
            let mut tiles = vec![tile(format!("variant-{part}-any"), "", None, allowed.is_empty(), &p).on_click(move |_, _, cx| set(cx, &s, &k, None)).into_any_element()];
            for variant in &variants {
                let image = self.thumb(variant_url(&spec, &part, variant, optional), cx);
                let (s, k, v, all) = (style.clone(), part.clone(), variant.clone(), variants.clone());
                tiles.push(
                    tile(format!("variant-{part}-{variant}"), variant, image, allowed.contains(variant), &p)
                        .on_click(move |_, _, cx| toggle_variant(cx, &s, &k, &v, &all))
                        .into_any_element(),
                );
            }
            body = body
                .child(
                    div().text_xs().text_color(p.subtle).child(format!("Pick the {} that may appear; each user gets one of them. Any: all of them.", label(&part).to_lowercase())),
                )
                .child(div().flex().flex_wrap().gap(px(6.)).children(tiles));
        }

        // Colours, how often optional parts show, and anything else.
        let mut rows: Vec<AnyElement> = Vec::new();
        for def in defs.iter() {
            let title = label(&def.key);
            match &def.kind {
                OptionKind::Variants(_) => {}
                OptionKind::Colors(defaults) => {
                    let input = self.color_input(&style, &def.key, &chosen(&opts, &def.key), defaults, window, cx);
                    rows.push(row(title, "Hex colours, comma-separated; empty keeps the style's own.", div().w(px(260.)).child(Input::new(&input)), &p).into_any_element());
                }
                OptionKind::Probability(default) => {
                    let value = number(&opts, &def.key).unwrap_or(*default);
                    let part = def.key.trim_end_matches("Probability");
                    let hint = if is_part(part) {
                        format!("How often {} appear. Default {default}%.", label(part).to_lowercase())
                    } else {
                        format!("Default {default}%.")
                    };
                    rows.push(number_row(&style, &def.key, title, hint, value, (0, 100, 10), "%", &p));
                }
                OptionKind::Number { min, max, default } => {
                    let value = number(&opts, &def.key).unwrap_or(*default);
                    let step = ((max - min) / 20).max(1);
                    rows.push(number_row(&style, &def.key, title, format!("Default {default}."), value, (*min, *max, step), "", &p));
                }
                OptionKind::Flag(default) => {
                    let on = matches!(opts.get(&def.key), Some(OptValue::Flag(true))) || (*default && !matches!(opts.get(&def.key), Some(OptValue::Flag(false))));
                    let (s, k) = (style.clone(), def.key.clone());
                    rows.push(row(title, String::new(), switch(format!("opt-{}", def.key), on, &p, move |cx| set(cx, &s, &k, Some(OptValue::Flag(!on)))), &p).into_any_element());
                }
            }
        }
        if !rows.is_empty() {
            body = body.child(card(rows, &p));
        }
        let reset = style.clone();
        body.child(div().flex().child(pill("parts-reset", format!("Reset {style} parts"), AppIcon::Refresh, false, &p).on_click(cx.listener(move |this, _, _, cx| {
            this.clear_inputs(&reset);
            prefs::update(cx, |p| {
                p.avatar.options.remove(&reset);
            });
        }))))
        .into_any_element()
    }
}

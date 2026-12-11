//! Browser: the system default, a detected browser, or any program, and
//! whether links open in a private window; then your own Copy formats.

#[path = "copy_formats.rs"]
mod formats;

use std::path::PathBuf;

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, Render, SharedString, Subscription, Window, div, px};

use super::controls::{card, heading, row, switch};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;
use crate::ui::reach::Reach as _;
use crate::util::browser::{self, BrowserPref};

pub struct BrowserForm {
    formats: Entity<formats::FormatsForm>,
    custom: Entity<InputState>,
    found: Vec<(&'static str, PathBuf)>,
    _sub: Subscription,
}

impl BrowserForm {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let found = browser::detected();
        let current = browser::get(cx).program;
        let custom_path = current.filter(|path| !found.iter().any(|(_, p)| p == path));
        let custom = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder(if cfg!(windows) { r"C:\path\to\browser.exe" } else { "/path/to/browser" });
            if let Some(path) = &custom_path {
                s.set_value(path.display().to_string(), window, cx);
            }
            s
        });
        let sub = cx.subscribe_in(&custom, window, |this, _, event: &InputEvent, _, cx| {
            if let InputEvent::PressEnter { .. } = event {
                this.use_custom(cx);
            }
        });
        Self { custom, found, formats: cx.new(|cx| formats::FormatsForm::new(window, cx)), _sub: sub }
    }

    fn use_custom(&mut self, cx: &mut Context<Self>) {
        let text = self.custom.read(cx).value().trim().trim_matches('"').to_string();
        if !text.is_empty() {
            choose(Some(PathBuf::from(text)), cx);
        }
    }
}

fn choose(program: Option<PathBuf>, cx: &mut App) {
    let private = browser::get(cx).private;
    browser::set(BrowserPref { program, private }, cx);
}

fn option(id: SharedString, name: SharedString, detail: Option<String>, selected: bool, p: &Palette, pick: impl Fn(&mut App) + 'static) -> AnyElement {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(12.))
        .py(px(10.))
        .cursor_pointer()
        .reach(name.clone(), p)
        .on_click(move |_, _, cx| pick(cx))
        .child(
            div()
                .size(px(16.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_2()
                .border_color(if selected { p.ember } else { p.border })
                .when(selected, |el| el.child(div().size(px(6.)).rounded_full().bg(p.ember))),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(div().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(name))
                .when_some(detail, |el, detail| el.child(div().text_xs().text_color(p.subtle).truncate().child(detail))),
        )
        .into_any_element()
}

impl Render for BrowserForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let pref = browser::get(cx);
        let mut options =
            vec![option("browser-system".into(), "System default".into(), Some("Whatever your operating system opens links with.".into()), pref.program.is_none(), &p, |cx| {
                choose(None, cx)
            })];
        let mut is_custom = pref.program.is_some();
        for (ix, (name, path)) in self.found.iter().enumerate() {
            let selected = pref.program.as_ref() == Some(path);
            is_custom &= !selected;
            let chosen = path.clone();
            options.push(option(format!("browser-found-{ix}").into(), (*name).into(), Some(path.display().to_string()), selected, &p, move |cx| choose(Some(chosen.clone()), cx)));
        }
        let custom = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .pb(px(10.))
            .child(option("browser-custom".into(), "Another program".into(), Some("Paste the path to its executable, then press Enter.".into()), is_custom, &p, |_| {}))
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .pl(px(28.))
                    .child(div().flex_1().child(Input::new(&self.custom)))
                    .child(pill("browser-use", "Use", AppIcon::Check, false, &p).on_click(cx.listener(|this, _, _, cx| this.use_custom(cx)))),
            )
            .into_any_element();
        options.push(custom);
        let private = pref.private;
        let can_private = pref.program.is_some();
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(heading("Open links with", &p))
            .child(card(options, &p))
            .child(heading("Privacy", &p))
            .child(card(
                [row(
                    "Private window",
                    if can_private {
                        "Incognito / InPrivate / private window, where the browser supports it."
                    } else {
                        "Choose a specific browser above to use this."
                    },
                    switch("browser-private", private && can_private, &p, move |cx| {
                        let mut next = browser::get(cx);
                        next.private = !private;
                        browser::set(next, cx);
                    }),
                    &p,
                )
                .into_any_element()],
                &p,
            ))
            .child(
                div()
                    .flex()
                    .pt(px(10.))
                    .child(pill("browser-test", "Test: open Hacker News", AppIcon::External, false, &p).on_click(|_, _, cx| browser::open("https://news.ycombinator.com", cx))),
            )
            .child(self.formats.clone())
    }
}

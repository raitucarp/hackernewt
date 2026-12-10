//! Settings → Mute & highlight → Word alerts: the words watched for in new
//! comments, and the latest mentions found (see `state::word_alerts`). A
//! mention opens the comment in its thread.

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, Render, SharedString, Subscription, Window, div, px};

use super::super::controls::{card, heading};
use crate::state::word_alerts::{self, Mention};
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;
use crate::ui::reach::Reach as _;
use crate::util::time;

pub struct WordAlertsPane {
    input: Entity<InputState>,
    _subs: Vec<Subscription>,
}

impl WordAlertsPane {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Your product's name, say, then Enter"));
        let subs = vec![cx.subscribe_in(&input, window, |this, _, event: &InputEvent, window, cx| {
            if let InputEvent::PressEnter { .. } = event {
                this.add(window, cx);
            }
        })];
        Self { input, _subs: subs }
    }

    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.input.read(cx).value().to_string();
        if let Some(said) = word_alerts::add(&text, cx) {
            self.input.update(cx, |s, cx| s.set_value("", window, cx));
            window.push_notification(said, cx);
        }
    }
}

fn chip(word: &str, p: &Palette) -> AnyElement {
    let gone = word.to_string();
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .pl(px(10.))
        .pr(px(4.))
        .py(px(2.))
        .rounded_full()
        .bg(gradient::with_alpha(p.lagoon, if p.dark { 0.14 } else { 0.11 }))
        .border_1()
        .border_color(gradient::with_alpha(p.lagoon, 0.22))
        .text_xs()
        .font_weight(gpui_kit::FontWeight::MEDIUM)
        .text_color(p.lagoon)
        .child(word.to_string())
        .child(
            div()
                .id(SharedString::from(format!("alert-word-{word}")))
                .size(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .cursor_pointer()
                .reach(format!("Stop watching {word}"), p)
                .hover(|el| el.bg(p.surface_hover))
                .on_click(move |_, _, cx| word_alerts::remove(&gone, cx))
                .child(glyph(AppIcon::WinClose, 9., p.subtle)),
        )
        .into_any_element()
}

fn mention_row(m: &Mention, p: &Palette) -> AnyElement {
    let id = m.id;
    div()
        .id(SharedString::from(format!("mention-{id}")))
        .flex()
        .flex_col()
        .gap(px(2.))
        .px(px(10.))
        .py(px(8.))
        .rounded(px(10.))
        .cursor_pointer()
        .reach(format!("{} in {}", m.by, m.story), p)
        .hover(|el| el.bg(p.surface_hover))
        .on_click(move |_, _, cx| AppState::go(Route::Item(id), cx))
        .child(
            div()
                .flex()
                .gap(px(6.))
                .text_xs()
                .child(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(m.by.clone()))
                .child(div().text_color(p.lagoon).child(format!("\u{201c}{}\u{201d}", m.word)))
                .child(div().flex_1().min_w_0().truncate().text_color(p.muted).child(format!("in {}", m.story)))
                .child(div().flex_none().text_color(p.subtle).child(time::ago(m.time))),
        )
        .child(div().text_sm().text_color(p.text).line_clamp(2).child(m.text.clone()))
        .into_any_element()
}

impl Render for WordAlertsPane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let alerts = word_alerts::get(cx).clone();
        let words = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .py(px(12.))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(6.))
                    .children(alerts.words.iter().map(|w| chip(w, &p)))
                    .when(alerts.words.is_empty(), |el| el.child(div().text_xs().text_color(p.subtle).child("No words watched yet"))),
            )
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(div().flex_1().child(Input::new(&self.input)))
                    .child(pill("alert-word-add", "Add", AppIcon::Plus, false, &p).on_click(cx.listener(|this, _, window, cx| this.add(window, cx)))),
            );
        let found = (!alerts.found.is_empty()).then(|| {
            let clear = pill("mentions-clear", "Clear", AppIcon::Close, false, &p).on_click(|_, _, cx| word_alerts::clear_found(cx));
            let head = div()
                .flex()
                .items_center()
                .pt(px(6.))
                .child(div().flex_1().text_xs().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.muted).child("Latest mentions"))
                .child(clear);
            div().flex().flex_col().gap(px(2.)).pb(px(8.)).child(head).children(alerts.found.iter().take(8).map(|m| mention_row(m, &p)))
        });
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(heading("Word alerts", &p))
            .child(
                div()
                    .text_sm()
                    .text_color(p.muted)
                    .pb(px(8.))
                    .child("Words to watch for in new comments anywhere on Hacker News, checked every five minutes. A mention brings a notification, and opens in its thread."),
            )
            .child(card([words.into_any_element()].into_iter().chain(found.map(IntoElement::into_any_element)), &p))
    }
}

//! Settings → Mute & highlight → Fold words: the words that fold comments
//! into one line in threads, without muting stories (see
//! `state::fold_words`). Each is a chip with a button that drops it; a box
//! adds more.

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, Render, SharedString, Subscription, Window, div, px};

use super::super::controls::{card, heading};
use crate::state::fold_words;
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;
use crate::ui::reach::Reach as _;

pub struct FoldWordsPane {
    input: Entity<InputState>,
    _subs: Vec<Subscription>,
}

impl FoldWordsPane {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("A word you'd rather skim past, then Enter"));
        let subs = vec![cx.subscribe_in(&input, window, |this, _, event: &InputEvent, window, cx| {
            if let InputEvent::PressEnter { .. } = event {
                this.add(window, cx);
            }
        })];
        Self { input, _subs: subs }
    }

    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.input.read(cx).value().to_string();
        if let Some(said) = fold_words::add(&text, cx) {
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
        .bg(gradient::with_alpha(p.muted, if p.dark { 0.16 } else { 0.12 }))
        .border_1()
        .border_color(gradient::with_alpha(p.muted, 0.25))
        .text_xs()
        .font_weight(gpui_kit::FontWeight::MEDIUM)
        .text_color(p.text)
        .child(word.to_string())
        .child(
            div()
                .id(SharedString::from(format!("fold-word-{word}")))
                .size(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .cursor_pointer()
                .reach(format!("Stop folding {word}"), p)
                .hover(|el| el.bg(p.surface_hover))
                .on_click(move |_, _, cx| fold_words::remove(&gone, cx))
                .child(glyph(AppIcon::WinClose, 9., p.subtle)),
        )
        .into_any_element()
}

impl Render for FoldWordsPane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let words = fold_words::list(cx);
        let body = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .py(px(12.))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(6.))
                    .children(words.iter().map(|w| chip(w, &p)))
                    .when(words.is_empty(), |el| el.child(div().text_xs().text_color(p.subtle).child("No fold words yet"))),
            )
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(div().flex_1().child(Input::new(&self.input)))
                    .child(pill("fold-word-add", "Add", AppIcon::Plus, false, &p).on_click(cx.listener(|this, _, window, cx| this.add(window, cx)))),
            );
        let about = "Comments holding one of these words fold into one line in threads; Show opens one. Unlike a muted word, stories that mention it stay in your feeds.";
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(heading("Fold words", &p))
            .child(div().text_sm().text_color(p.muted).pb(px(8.)).child(about))
            .child(card([body.into_any_element()], &p))
    }
}

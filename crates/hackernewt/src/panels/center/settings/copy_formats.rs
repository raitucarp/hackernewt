//! Settings → Browser → Copy formats: your own lines for a story's Copy ▸
//! menu (see `state::copy_formats`). Each shows how it fills in for an
//! example story; a name already used replaces that format.

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, Render, SharedString, Subscription, Window, div, px};
use hn_api::Item;

use super::super::controls::{card, heading, row};
use crate::state::copy_formats::{self, PLACEHOLDERS};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

pub struct FormatsForm {
    name: Entity<InputState>,
    line: Entity<InputState>,
    _subs: Vec<Subscription>,
}

impl FormatsForm {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx).placeholder("Name, such as Slack"));
        let line = cx.new(|cx| InputState::new(window, cx).placeholder("*{title}* {url} ({points} points)"));
        let enter = |this: &mut Self, _: &Entity<InputState>, event: &InputEvent, window: &mut Window, cx: &mut Context<Self>| {
            if let InputEvent::PressEnter { .. } = event {
                this.add(window, cx);
            }
        };
        let _subs = vec![cx.subscribe_in(&name, window, enter), cx.subscribe_in(&line, window, enter)];
        Self { name, line, _subs }
    }

    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (name, line) = (self.name.read(cx).value().to_string(), self.line.read(cx).value().to_string());
        let said = match copy_formats::add(&name, &line, cx) {
            Ok(said) => {
                self.name.update(cx, |s, cx| s.set_value("", window, cx));
                self.line.update(cx, |s, cx| s.set_value("", window, cx));
                said
            }
            Err(why) => why.to_string(),
        };
        window.push_notification(said, cx);
    }
}

/// The story each format is tried on.
fn example() -> Item {
    let url = Some("https://driftwoodnotes.app/".to_string());
    Item { id: 47100001, title: Some("Show HN: Driftwood".into()), url, by: Some("mirelle".into()), score: 742, descendants: 16, ..Item::default() }
}

impl Render for FormatsForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let story = example();
        let mut rows: Vec<AnyElement> = copy_formats::all(cx)
            .into_iter()
            .enumerate()
            .map(|(ix, f)| {
                let gone = f.name.clone();
                let remove =
                    pill(SharedString::from(format!("copy-format-remove-{ix}")), "Remove", AppIcon::Close, false, &p).on_click(move |_, _, cx| copy_formats::remove(&gone, cx));
                let name = match ix < 9 {
                    true => format!("Copy as {} · {}", f.name, crate::keys_copy::keys(ix).join("+")),
                    false => format!("Copy as {}", f.name),
                };
                row(name, copy_formats::fill(&f.line, &story), remove, &p).into_any_element()
            })
            .collect();
        let add = pill("copy-format-add", "Add", AppIcon::Plus, true, &p).on_click(cx.listener(|this, _, window, cx| this.add(window, cx)));
        let inputs = div().flex().gap(px(8.)).py(px(10.)).child(div().w(px(160.)).child(Input::new(&self.name))).child(div().flex_1().child(Input::new(&self.line))).child(add);
        rows.push(inputs.into_any_element());
        let keys = PLACEHOLDERS.iter().map(|(key, what)| format!("{key} {what}")).collect::<Vec<_>>().join(" · ");
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .pt(px(22.))
            .child(heading("Copy formats", &p))
            .child(div().text_xs().text_color(p.muted).pb(px(4.)).child(format!(
                "Your own lines in a story's Copy menu; the first nine also copy the selected story with {}+1 to 9. Placeholders: {keys}.",
                crate::keys_copy::keys(0)[..2].join("+")
            )))
            .child(card(rows, &p))
    }
}

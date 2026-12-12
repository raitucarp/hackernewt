//! Mute & highlight: words, sites and people to hide from every feed, and
//! ones to mark with an amber edge (and, optionally, announce). Under the
//! mutes, the ones that end (see `for_a_while`).

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, Render, SharedString, Subscription, Window, div, px};

#[path = "fold_words.rs"]
mod fold_words;
#[path = "for_a_while.rs"]
mod for_a_while;
#[path = "word_alerts.rs"]
mod word_alerts;

use super::controls::{card, heading, row, switch};
use super::filter_rows::{RuleRow, rule_row};
use crate::state::filters::{self, Kind, Which};
use crate::state::prefs;
use crate::theme::Palette;

/// One input per list and kind, in [`Kind::ALL`] order.
pub struct FiltersPane {
    mute: Vec<Entity<InputState>>,
    highlight: Vec<Entity<InputState>>,
    alerts: Entity<word_alerts::WordAlertsPane>,
    fold: Entity<fold_words::FoldWordsPane>,
    _subs: Vec<Subscription>,
}

fn placeholder(kind: Kind) -> &'static str {
    match kind {
        Kind::Word => "A word or phrase, then Enter",
        Kind::Site => "example.com, then Enter",
        Kind::Person => "A username, then Enter",
    }
}

#[path = "mute_preview.rs"]
mod mute_preview;
#[path = "site_offers.rs"]
mod site_offers;

impl FiltersPane {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut subs = Vec::new();
        let mut inputs = |which: Which, subs: &mut Vec<Subscription>, cx: &mut Context<Self>| {
            Kind::ALL
                .iter()
                .map(|kind| {
                    let kind = *kind;
                    let input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder(kind)));
                    subs.push(cx.subscribe_in(&input, window, move |this, _, event: &InputEvent, window, cx| {
                        match event {
                            InputEvent::PressEnter { .. } => this.add(which, kind, window, cx),
                            // What a word would hide shows as it's typed.
                            InputEvent::Change if which == Which::Mute => cx.notify(),
                            _ => {}
                        }
                    }));
                    input
                })
                .collect::<Vec<_>>()
        };
        let mute = inputs(Which::Mute, &mut subs, cx);
        let highlight = inputs(Which::Highlight, &mut subs, cx);
        let alerts = cx.new(|cx| word_alerts::WordAlertsPane::new(window, cx));
        let fold = cx.new(|cx| fold_words::FoldWordsPane::new(window, cx));
        Self { mute, highlight, alerts, fold, _subs: subs }
    }

    fn input(&self, which: Which, kind: Kind) -> &Entity<InputState> {
        let ix = Kind::ALL.iter().position(|k| *k == kind).unwrap_or(0);
        match which {
            Which::Mute => &self.mute[ix],
            Which::Highlight => &self.highlight[ix],
        }
    }

    pub(super) fn add(&mut self, which: Which, kind: Kind, window: &mut Window, cx: &mut Context<Self>) {
        let input = self.input(which, kind).clone();
        let text = input.read(cx).value().to_string();
        if let Some(said) = filters::add(which, kind, &text, cx) {
            input.update(cx, |s, cx| s.set_value("", window, cx));
            window.push_notification(said, cx);
        }
    }

    fn list(&self, which: Which, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let rows = Kind::ALL.iter().map(|kind| {
            let now = hn_cache::now();
            let ends = |v: &String| (which == Which::Mute).then(|| filters::expiry::ends(*kind, v, cx)).flatten().map(|until| filters::expiry::left(until, now));
            let values = filters::lists(cx).get(which).list(*kind).iter().map(|v| (v.clone(), ends(v))).collect();
            let add = cx.listener(move |this: &mut Self, _, window, cx| this.add(which, *kind, window, cx));
            rule_row(RuleRow { which, kind: *kind, values, input: Input::new(self.input(which, *kind)).into_any_element(), add: Box::new(add) }, p)
        });
        card(rows, p).into_any_element()
    }
}

impl Render for FiltersPane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let notify = prefs::get(cx).notify_highlights;
        let hide = !crate::state::filters::lists(cx).keep_comments;
        let about = |text: &'static str| div().text_sm().text_color(p.muted).pb(px(8.)).child(SharedString::from(text));
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(heading("Mute", &p))
            .child(about("Stories that match are left out of every feed, the boards, Rising and Live activity. Their threads still open from a link."))
            .child(self.list(Which::Mute, &p, cx))
            .children(for_a_while::card(&p, cx))
            .children(site_offers::card(&p, cx))
            .children(Kind::ALL.iter().filter_map(|kind| mute_preview::line(*kind, &self.input(Which::Mute, *kind).read(cx).value(), &p, cx)))
            .child(card(
                [row(
                    "Also hide comments",
                    "Comments by muted people, or holding a muted word, fold into one line in threads. Show opens one.",
                    switch("mute-comments", hide, &p, move |cx| crate::state::filters::set_keep_comments(hide, cx)),
                    &p,
                )
                .into_any_element()],
                &p,
            ))
            .child(div().h(px(18.)))
            .child(heading("Highlight", &p))
            .child(about("Stories that match get an amber edge and a tag saying why, in every feed."))
            .child(self.list(Which::Highlight, &p, cx))
            .child(card(
                [row(
                    "Notify me about new highlighted stories",
                    "A system notification when a new story matches, while HackerNewt is in the background.",
                    switch("notify-highlights", notify, &p, move |cx| prefs::update(cx, |p| p.notify_highlights = !notify)),
                    &p,
                )
                .into_any_element()],
                &p,
            ))
            .child(div().h(px(18.)))
            .child(self.fold.clone())
            .child(div().h(px(18.)))
            .child(self.alerts.clone())
            .child(div().pt(px(10.)).text_xs().text_color(p.subtle).child("Words match whole words, ignoring case. Sites include their subdomains. Saved on this computer only."))
    }
}

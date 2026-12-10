//! The Who is hiring board (see `state::hiring`): every posting in this
//! month's thread as a card, with a box to filter by any words (a
//! language, a city, a company) and switches for Remote, Onsite and Visa.

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, ListAlignment, ListState, Render, Subscription, Window, div, list, px};

use super::hiring_card;
use crate::state::hiring::{self, Board, Filter, Posting};
use crate::theme::Palette;
use crate::ui::skeleton::PostSkeleton;

pub struct HiringView {
    pub(super) input: Entity<InputState>,
    pub(super) filter: Filter,
    /// The postings the filter keeps, as indexes into the board's.
    shown: Vec<usize>,
    list: ListState,
    /// The board the rows were made for.
    seen: Option<Board>,
    _subs: Vec<Subscription>,
}

impl HiringView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Filter: rust, berlin, senior…"));
        let subs = vec![
            cx.subscribe(&input, |this, input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.filter.words = input.read(cx).value().split_whitespace().map(str::to_lowercase).collect();
                    this.refilter(cx);
                }
            }),
            cx.observe_global::<hiring::Hiring>(|this, cx| this.refilter(cx)),
        ];
        let mut this = Self { input, filter: Filter::default(), shown: Vec::new(), list: ListState::new(0, ListAlignment::Top, px(800.)), seen: None, _subs: subs };
        this.refilter(cx);
        this
    }

    /// Work out what shows after the board or the filter changed.
    pub(super) fn refilter(&mut self, cx: &mut Context<Self>) {
        let board = hiring::board(cx);
        self.shown = match &board {
            Board::Ready { postings, .. } => postings.iter().enumerate().filter(|(_, p)| self.filter.keeps(p)).map(|(i, _)| i).collect(),
            _ => Vec::new(),
        };
        self.seen = Some(board);
        self.list.reset(self.shown.len());
        cx.notify();
    }

    pub(super) fn counts(&self) -> (usize, usize) {
        match &self.seen {
            Some(Board::Ready { postings, .. }) => (self.shown.len(), postings.len()),
            _ => (0, 0),
        }
    }

    fn posting(&self, ix: usize) -> Option<&Posting> {
        match &self.seen {
            Some(Board::Ready { postings, .. }) => postings.get(*self.shown.get(ix)?),
            _ => None,
        }
    }

    pub(super) fn board(&self) -> Option<&Board> {
        self.seen.as_ref()
    }
}

impl Render for HiringView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let header = hiring_card::header(self, &p, cx);
        let body = match &self.seen {
            Some(Board::Ready { .. }) if self.shown.is_empty() => {
                div().px(px(20.)).py(px(16.)).text_sm().text_color(p.muted).child("No postings match. Try fewer words or switches.").into_any_element()
            }
            Some(Board::Ready { .. }) => {
                let view = cx.entity().downgrade();
                list(self.list.clone(), move |ix, _, cx| {
                    let card = view.update(cx, |this, cx| this.posting(ix).cloned().map(|posting| hiring_card::card(&posting, cx)));
                    div().w_full().px(px(12.)).pt(px(10.)).children(card.ok().flatten()).into_any_element()
                })
                .size_full()
                .into_any_element()
            }
            Some(Board::Failed) => div()
                .px(px(20.))
                .py(px(16.))
                .text_sm()
                .text_color(p.muted)
                .child("Couldn't find this month's Who is hiring thread. Check your connection and refresh.")
                .into_any_element(),
            _ => div().children((0..4).map(|_| PostSkeleton::new(3))).into_any_element(),
        };
        div().size_full().flex().flex_col().child(header).child(div().flex_1().min_h_0().child(body))
    }
}

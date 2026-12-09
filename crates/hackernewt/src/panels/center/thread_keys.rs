//! Keyboard reading in a thread. j/k move over the parents, the focused
//! post, then each reply card in reading order (or each match while
//! finding); Enter opens what is selected, o opens the story's link.

use gpui_kit::{Context, ListOffset, px};
use hn_api::ItemId;

use super::thread::{Row, ThreadView};
use crate::state::{AppState, Route, reading};

/// Room left above a picked card for the pinned story bar.
const ABOVE: f32 = 96.;

/// Where j/k can stop.
#[derive(Clone, Copy, PartialEq)]
enum Stop {
    Row(usize),
    Reply(ItemId),
}

impl ThreadView {
    fn stops(&self, cx: &Context<Self>) -> Vec<Stop> {
        let store = AppState::items(cx).read(cx);
        let kids = self.item(self.id, cx).map(|i| i.kids).unwrap_or_default();
        let shown = &kids[..self.shown.min(kids.len())];
        let mut stops = Vec::new();
        for (ix, (row, _)) in self.rows.iter().enumerate() {
            match row {
                Row::Ancestor(_) | Row::Focus | Row::Match(_) => stops.push(Stop::Row(ix)),
                Row::Replies => stops.extend(shown.iter().filter(|id| store.get(**id).is_some_and(|i| i.is_visible())).map(|&id| Stop::Reply(id))),
                _ => {}
            }
        }
        stops
    }

    /// Move the keyboard selection by `delta`; the first press selects the
    /// post you opened.
    pub fn select(&mut self, delta: isize, cx: &mut Context<Self>) {
        let stops = self.stops(cx);
        let here = match self.picked {
            Some(id) => Some(Stop::Reply(id)),
            None => self.selected.map(Stop::Row),
        };
        let focus = self.rows.iter().position(|(r, _)| *r == Row::Focus).unwrap_or(0);
        let next = match here.and_then(|h| stops.iter().position(|s| *s == h)) {
            Some(pos) => (pos as isize + delta).clamp(0, stops.len() as isize - 1) as usize,
            // Home and End with nothing picked go to the first or last.
            None if delta.abs() > 1 => {
                if delta > 0 {
                    stops.len().saturating_sub(1)
                } else {
                    0
                }
            }
            None => stops.iter().position(|s| *s == Stop::Row(focus)).unwrap_or(0),
        };
        match stops.get(next).copied() {
            Some(Stop::Row(ix)) => {
                (self.selected, self.picked) = (Some(ix), None);
                self.list.scroll_to_reveal_item(ix);
                // A match picked by the keyboard is the current one too.
                if let (Some(Row::Match(id)), Some(find)) = (self.rows.get(ix).map(|r| r.0), self.find.as_mut()) {
                    find.current = find.matches.iter().position(|m| *m == id).unwrap_or(find.current);
                }
            }
            Some(Stop::Reply(id)) => (self.selected, self.picked, self.reveal) = (None, Some(id), true),
            None => return,
        }
        cx.notify();
    }

    /// Scroll to the picked reply card, if asked to. Called while drawing:
    /// the masonry's heights are freshest then.
    pub(super) fn scroll_to_reply(&mut self, cx: &Context<Self>) {
        if !std::mem::take(&mut self.reveal) {
            return;
        }
        let Some(ix) = self.rows.iter().position(|(r, _)| *r == Row::Replies) else { return };
        let Some(top) = self.picked.and_then(|id| self.reply_top(id, cx)) else { return };
        // Near the top of the replies, start from the reply box above them,
        // so the pinned bar covers neither the line over them nor the card.
        let offset = if top < ABOVE {
            ListOffset { item_ix: ix.saturating_sub(2), offset_in_item: px(0.) }
        } else {
            ListOffset { item_ix: ix, offset_in_item: px(top - ABOVE) }
        };
        self.list.scroll_to(offset);
        // scroll_to alone does not mark the list changed; this does, and
        // re-measures nothing.
        self.list.remeasure_items(0..0);
    }

    pub fn open_selected(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.picked {
            AppState::go(Route::Item(id), cx);
            return;
        }
        match self.selected.and_then(|ix| self.rows.get(ix)).map(|r| r.0) {
            Some(Row::Ancestor(id) | Row::Match(id)) => AppState::go(Route::Item(id), cx),
            _ => self.open_link(cx),
        }
    }

    pub fn open_link(&mut self, cx: &mut Context<Self>) {
        if let Some(item) = self.item(self.id, cx) {
            reading::mark_read(&item, cx);
            crate::util::browser::open(&item.link(), cx);
        }
    }
}

//! Keyboard reading in a thread: j/k move over the parents and the focused
//! post, Enter opens the selected parent, o opens the link.

use gpui_kit::Context;

use super::thread::{Row, ThreadView};
use crate::state::{AppState, Route, reading};

impl ThreadView {
    /// Move the keyboard selection by `delta` over posts (not the header).
    pub fn select(&mut self, delta: isize, cx: &mut Context<Self>) {
        let selectable: Vec<usize> = self.rows.iter().enumerate().filter(|(_, (r, _))| matches!(r, Row::Ancestor(_) | Row::Focus)).map(|(ix, _)| ix).collect();
        let focus = self.rows.iter().position(|(r, _)| *r == Row::Focus).unwrap_or(0);
        let at = self.selected.and_then(|s| selectable.iter().position(|ix| *ix == s));
        let next = match at {
            Some(pos) => (pos as isize + delta).clamp(0, selectable.len() as isize - 1) as usize,
            None => selectable.iter().position(|ix| *ix == focus).unwrap_or(0),
        };
        if let Some(&ix) = selectable.get(next) {
            self.selected = Some(ix);
            self.list.scroll_to_reveal_item(ix);
            cx.notify();
        }
    }

    pub fn open_selected(&mut self, cx: &mut Context<Self>) {
        match self.selected.and_then(|ix| self.rows.get(ix)).map(|r| r.0) {
            Some(Row::Ancestor(id)) => AppState::go(Route::Item(id), cx),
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

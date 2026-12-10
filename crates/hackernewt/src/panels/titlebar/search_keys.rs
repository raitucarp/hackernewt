//! The search list by keyboard: Up and Down move a highlight through the
//! results, Esc closes the list. Enter comes through the field (see
//! `SearchBox::run_now`), which opens the highlighted result.

use gpui_kit::{Context, KeyDownEvent, Window};

use super::search::SearchBox;
use crate::state::{AppState, Route};

/// The row after `from` when moving `by` through `len` rows, wrapping.
/// With nothing picked yet, Down picks the top row and Up the last.
fn next(from: Option<usize>, by: isize, len: usize) -> usize {
    match from {
        None if by > 0 => 0,
        None => len - 1,
        Some(ix) => (ix as isize + by).rem_euclid(len as isize) as usize,
    }
}

impl SearchBox {
    /// Move the highlight `by` rows.
    fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        let len = if self.showing_recent(cx) {
            self.recent.len()
        } else {
            self.results.as_ref().map_or(0, |r| r.hits.len())
        };
        if len == 0 || self.jump.is_some() {
            return;
        }
        // Down on the last result fetches the next page and moves into it.
        if by > 0 && self.selected == Some(len - 1) && self.results.as_ref().is_some_and(super::search_more::has_more) {
            self.show_more(true, cx);
            return;
        }
        let ix = next(self.selected, by, len);
        self.selected = Some(ix);
        self.rows_scroll.scroll_to_item(ix);
        cx.notify();
    }

    /// Open the result at `ix` and close the list.
    pub(super) fn open_hit(&mut self, ix: usize, cx: &mut Context<Self>) {
        let id = self.results.as_ref().and_then(|r| r.hits.get(ix)).and_then(|hit| hit.id());
        if let Some(id) = id {
            self.remember(cx);
            self.close(cx);
            AppState::go(Route::Item(id), cx);
        }
    }

    /// Keys while the list shows. They arrive before the field sees them;
    /// Enter is left to the field, whose own handler fires either way. Esc
    /// closes the list, and a second Esc goes back to reading.
    pub(super) fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open {
            // Esc with the list already closed leaves the box for reading.
            if event.keystroke.key == "escape" {
                window.dispatch_action(Box::new(crate::keys::FocusReader), cx);
                cx.stop_propagation();
            }
            return;
        }
        match event.keystroke.key.as_str() {
            "down" => self.step(1, cx),
            "up" => self.step(-1, cx),
            "escape" => self.close(cx),
            _ => return,
        }
        cx.stop_propagation();
    }
}

#[cfg(test)]
mod tests {
    use super::next;

    #[test]
    fn arrows_wrap_and_start_at_the_ends() {
        assert_eq!(next(None, 1, 5), 0);
        assert_eq!(next(None, -1, 5), 4);
        assert_eq!(next(Some(4), 1, 5), 0);
        assert_eq!(next(Some(0), -1, 5), 4);
        assert_eq!(next(Some(2), 1, 5), 3);
    }
}

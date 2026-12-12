//! The Saved page from the keyboard (see `keys_later`): j/k select a card
//! in page order, Enter opens it, O its link; Alt+arrows move it in the
//! collection's own order, D steps its read-by date, T tags it.

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Context, Window};
use hn_api::ItemId;

use super::super::card_nav;
use super::SavedView;
use crate::state::collections::{self, Place};
use crate::state::read_by;

impl SavedView {
    /// The collection whose order the page shows, when it shows one.
    fn ordered(&self, cx: &App) -> Option<String> {
        self.filter.clone().filter(|_| self.query.read(cx).value().trim().is_empty() && self.tag.is_none() && !self.selecting)
    }

    pub fn select(&mut self, delta: isize, cx: &mut Context<Self>) {
        let ids: Vec<ItemId> = self.shown(cx).iter().map(|b| b.id).collect();
        if self.nav.select(&card_nav::visible(&ids, cx), delta) {
            cx.notify();
        }
    }

    pub fn open_selected(&mut self, cx: &mut Context<Self>) {
        self.nav.open(cx);
    }

    pub fn open_link(&mut self, cx: &mut Context<Self>) {
        self.nav.open_link(cx);
    }

    /// Alt+arrows: move the selected card within the collection shown.
    pub fn arrange(&mut self, to: Place, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.nav.selected else {
            window.push_notification("Select a card with j or k first", cx);
            return;
        };
        let Some(collection) = self.ordered(cx) else {
            window.push_notification("Open one collection, with nothing filtered, to change its order", cx);
            return;
        };
        collections::update(cx, |lib| lib.place(&collection, id, to));
    }

    /// T: the tag picker for the selected card.
    pub fn tag_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.nav.selected {
            Some(id) => crate::ui::tag_picker::open(id, window, cx),
            None => window.push_notification("Select a card with j or k first", cx),
        }
    }

    /// D: the next read-by date for the selected card, after the last none.
    pub fn read_by_next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.nav.selected else {
            window.push_notification("Select a card with j or k first", cx);
            return;
        };
        let now = jiff::ZonedDateTime::now();
        let choices = read_by::choices(&now);
        let next = next_date(&choices, read_by::get(id, cx));
        read_by::set(id, next.map(|(_, by)| by), cx);
        let said = next.map_or_else(|| "No read-by date".to_string(), |(label, _)| format!("Read by: {label}"));
        window.push_notification(said, cx);
        cx.notify();
    }
}

/// The choice after `now` (the first when there's none or an older date);
/// none after the last.
fn next_date(choices: &[(&'static str, i64)], now: Option<i64>) -> Option<(&'static str, i64)> {
    match now.and_then(|by| choices.iter().position(|(_, at)| *at == by)) {
        Some(at) => choices.get(at + 1).copied(),
        None => choices.first().copied(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn steps_through_the_dates_then_none() {
        let choices = [("Today", 10), ("Tomorrow", 20), ("In a week", 70)];
        let next = |now| super::next_date(&choices, now).map(|(label, _)| label);
        assert_eq!([next(None), next(Some(10)), next(Some(20)), next(Some(70)), next(Some(5))], [Some("Today"), Some("Tomorrow"), Some("In a week"), None, Some("Today")]);
    }
}

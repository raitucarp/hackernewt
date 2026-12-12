//! History: every story you've opened, latest first, under a heading for
//! each day, with how many comments came since. A box filters it by
//! title, site or poster, and searches the comments of every thread you
//! read as kept on this computer (see `hits`); j/k, Enter and o read it from the keyboard; a
//! row's menu can take a story out of the history again (with Undo).
//! Its header exports it as CSV and imports such a file back.

use std::collections::{HashMap, HashSet};

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Render, Subscription, Task, Window, div, px};
use hn_api::ItemId;
use hn_cache::ReadMark;

use super::card_nav::{self, CardNav};
mod calendar;
mod csv;
mod csv_import;
mod day;
mod hits;
mod later;
mod rows;
mod site;
mod stats;
mod week;
mod week_preview;
mod week_save;
mod year_image;
mod year_menu;
use crate::state::batch::Changed;
use crate::state::{AppState, day_notes, reading};
use crate::theme::Palette;

/// Words to put in the search box next time History draws, from a site's
/// page ("In History").
struct Asked(Option<String>);

impl gpui_kit::Global for Asked {}

/// Open History searching for `words`.
pub fn search_for(words: &str, cx: &mut App) {
    cx.set_global(Asked(Some(words.to_string())));
}

/// The most visits listed; older ones are still remembered.
const SHOWN: usize = 500;

pub struct HistoryView {
    pub(super) visits: Vec<(ItemId, ReadMark)>,
    pub(super) filter: Entity<InputState>,
    pub(super) nav: CardNav,
    /// The listed stories, to redraw when they load or change.
    watched: HashSet<ItemId>,
    /// Comments matching the search, by story; the search under way.
    pub(super) hits: HashMap<ItemId, Vec<hn_cache::thread_search::Hit>>,
    searching: Option<Task<()>>,
    _subs: Vec<Subscription>,
}

impl HistoryView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter = cx.new(|cx| InputState::new(window, cx).placeholder("Search history, comments too…"));
        let subs = vec![
            cx.subscribe(&filter, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.search(cx);
                    cx.notify();
                }
            }),
            cx.subscribe(&AppState::items(cx), |this, _, changed: &Changed<ItemId>, cx| {
                if changed.touches(&this.watched) {
                    cx.notify();
                }
            }),
            cx.observe_global::<reading::Reading>(|this, cx| {
                this.load(cx);
                cx.notify();
            }),
        ];
        let (hits, searching) = (HashMap::new(), None);
        let mut this = Self { visits: Vec::new(), filter, nav: CardNav::default(), watched: HashSet::new(), hits, searching, _subs: subs };
        this.load(cx);
        this
    }

    /// Read the history again and fetch the stories not loaded yet.
    fn load(&mut self, cx: &mut Context<Self>) {
        self.visits = reading::history(cx).into_iter().take(SHOWN).collect();
        let ids: Vec<ItemId> = self.visits.iter().map(|(id, _)| *id).collect();
        self.watched = ids.iter().copied().collect();
        AppState::items(cx).update(cx, |store, cx| store.ensure(ids, cx));
    }

    /// Search the comments of every thread in the history for the filter's words.
    fn search(&mut self, cx: &mut Context<Self>) {
        let words: Vec<String> = rows::words(&self.filter.read(cx).value()).into_iter().map(|w| w.to_lowercase()).collect();
        let stories = self.visits.iter().map(|(id, _)| *id).collect();
        let found = AppState::hub(cx).search_threads(stories, words);
        self.searching = Some(cx.spawn(async move |this, cx| {
            let found = found.await;
            let _ = this.update(cx, |this, cx| {
                this.hits = found;
                cx.notify();
            });
        }));
    }

    /// Reading stats over every visit, with the sites of those loaded.
    fn stats(&self, cx: &App) -> crate::state::reading_stats::Stats {
        let store = AppState::items(cx).read(cx);
        let visits: Vec<(i64, Option<String>)> = reading::history(cx).into_iter().map(|(id, m)| (m.at, store.get(id).and_then(|i| i.domain()))).collect();
        crate::state::reading_stats::of(&visits, hn_cache::now(), &jiff::tz::TimeZone::system())
    }

    /// The visits that match the filter, in order.
    pub(super) fn shown(&self, cx: &App) -> Vec<(ItemId, ReadMark)> {
        let words = rows::words(&self.filter.read(cx).value());
        let store = AppState::items(cx).read(cx);
        let matches = |id: &ItemId| store.get(*id).is_some_and(|item| rows::matches(&words, item)) || self.hits.contains_key(id);
        let (picked, only) = (day::picked(cx), site::picked(cx));
        let on_day = |at: i64| picked.is_none_or(|d| day::on(at, d));
        let on_site = |id: &ItemId| only.as_deref().is_none_or(|s| site::from(store.get(*id).and_then(|i| i.domain()).as_deref(), s));
        self.visits.iter().copied().filter(|(id, m)| on_day(m.at) && on_site(id) && (words.is_empty() || matches(id))).collect()
    }

    pub fn select(&mut self, delta: isize, cx: &mut Context<Self>) {
        let ids: Vec<ItemId> = self.shown(cx).into_iter().map(|(id, _)| id).collect();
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
}

impl Render for HistoryView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(words) = cx.try_global::<Asked>().and_then(|a| a.0.clone()) {
            cx.set_global(Asked(None));
            self.filter.update(cx, |f, cx| f.set_value(words, window, cx));
            self.search(cx);
        }
        let p = *Palette::get(cx);
        let shown = self.shown(cx);
        let (picked, only) = (day::picked(cx), site::picked(cx));
        let filtering = !self.filter.read(cx).value().trim().is_empty();
        let list = rows::list(&shown, self, &p, cx);
        let body = div()
            .child(rows::header(self.visits.len(), &self.filter, &p))
            .when(!filtering && !self.visits.is_empty(), |el| {
                el.child(week::section(&crate::state::weekly::now(cx), &p, cx))
                    .child(stats::card(&self.stats(cx), crate::state::reading_goal::get(cx), only.as_deref(), &p))
                    .child(calendar::card(&calendar::year(cx), picked, &day_notes::all(cx), &p))
                    .children(later::card(&crate::state::later_stats::now(cx), &p))
            })
            .children(picked.map(|d| day::bar(d, shown.len(), day_notes::get(d, cx), &p)))
            .children(only.as_deref().map(|s| site::bar(s, shown.len(), &p)))
            .when(self.visits.is_empty(), |el| el.child(rows::empty(&p)))
            .when(filtering && shown.is_empty() && !self.visits.is_empty(), |el| el.child(rows::no_match(&p)))
            .child(div().px(px(12.)).pb(px(24.)).flex().flex_col().gap(px(2.)).children(list));
        div()
            .size_full()
            .relative()
            .child(div().id("history").size_full().overflow_y_scroll().track_scroll(&self.nav.scroll).child(body))
            .child(crate::ui::scrollbar::overlay("history-scrollbar", &self.nav.scroll))
    }
}

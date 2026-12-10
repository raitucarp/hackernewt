//! Past front pages: the stories that made Hacker News' front page on any
//! day, most points first, like HN's "front?day=" page. Algolia's
//! `front_page` tag finds them; the stories load from the item store.

use std::collections::HashSet;

use gpui_kit::component::date_picker::{DatePickerEvent, DatePickerState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Render, SharedString, Subscription, Task, Window, div, px};
use hn_api::ItemId;
use hn_api::algolia::{SearchQuery, SearchTag};
use jiff::civil::Date;
use jiff::tz::TimeZone;

use super::cards::{self, Shape};
use super::domain::Status;
use super::past_header;
use crate::state::batch::{Changed, on_media};
use crate::state::{AppState, Route, prefs};
use crate::theme::Palette;
use crate::ui::masonry::{Heights, Key, Tile, fit, masonry};
use crate::ui::measure::Width;
use crate::ui::skeleton::PostSkeleton;

/// Today on this computer's calendar.
pub fn today() -> Date {
    jiff::ZonedDateTime::now().date()
}

/// The day before today, where Past opens.
pub fn yesterday() -> Date {
    today().yesterday().unwrap_or_default()
}

/// The Unix time `day` starts at, here.
fn start(day: Date) -> i64 {
    day.to_zoned_datetime(TimeZone::system()).map(|at| at.timestamp().as_second()).unwrap_or_default()
}

/// Show the front page of `day`, in this page's place.
pub fn go(day: Date, cx: &mut gpui_kit::App) {
    AppState::nav(cx).update(cx, |nav, cx| nav.replace(Route::Past(day.min(today())), cx));
}

pub struct PastView {
    pub(super) day: Date,
    ids: Vec<ItemId>,
    watched: HashSet<ItemId>,
    pub(super) status: Status,
    pub(super) picker: Entity<DatePickerState>,
    width: Width,
    heights: Heights,
    _fetch: Option<Task<()>>,
    _subs: Vec<Subscription>,
}

impl PastView {
    pub fn new(day: Date, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let last = today();
        let picker = cx.new(|cx| {
            let mut state = DatePickerState::new(window, cx).date_format("%B %-d, %Y").disabled_matcher(move |d: &Date| *d > last);
            state.set_date(day, window, cx);
            state
        });
        let mut subs = Vec::from(on_media(cx));
        subs.push(cx.subscribe(&AppState::items(cx), |this, _, changed: &Changed<ItemId>, cx| {
            if changed.touches(&this.watched) {
                this.watched = cards::ensure(&this.ids, cx);
                cx.notify();
            }
        }));
        subs.push(cx.subscribe(&picker, |this, _, event: &DatePickerEvent, cx| {
            let DatePickerEvent::Change(value) = event;
            if let Some(day) = value.start().map(|at| at.date()).filter(|d| *d != this.day) {
                go(day, cx);
            }
        }));
        let heights = Heights::new(cx, |_, _| {});
        let mut this = Self { day, ids: Vec::new(), watched: HashSet::new(), status: Status::Loading, picker, width: Width::default(), heights, _fetch: None, _subs: subs };
        this.load(cx);
        this
    }

    pub(super) fn load(&mut self, cx: &mut Context<Self>) {
        self.status = Status::Loading;
        let next = self.day.tomorrow().unwrap_or(self.day);
        let query = SearchQuery::new("").tag(SearchTag::FrontPage).since(start(self.day)).until(start(next)).per_page(60);
        let search = AppState::hub(cx).search(query);
        self._fetch = Some(cx.spawn(async move |this, cx| {
            let found = search.await;
            let _ = this.update(cx, |this, cx| {
                let Some(found) = found else {
                    this.status = Status::Failed;
                    return cx.notify();
                };
                let mut hits = found.hits;
                hits.sort_by_key(|h| std::cmp::Reverse(h.points.unwrap_or(0)));
                this.ids = hits.iter().filter_map(|h| h.id()).collect();
                this.watched = cards::ensure(&this.ids, cx);
                this.status = Status::Ready;
                cx.notify();
            });
        }));
    }

    pub(super) fn count(&self) -> usize {
        self.ids.len()
    }
}

impl Render for PastView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let shape = Shape::from_prefs(cx);
        let store = AppState::items(cx).read(cx);
        let tiles: Vec<Tile> = self
            .ids
            .iter()
            .filter_map(|&id| match store.get(id) {
                Some(item) if item.is_visible() => Some(cards::tile("past", store, item.clone(), shape, &p)),
                Some(_) => None,
                None => Some(Tile::new(Key::Pending(id), 6, PostSkeleton::new(2))),
            })
            .collect();
        let columns = fit(prefs::get(cx).columns, self.width.get() - 24., 10.);
        let empty = tiles.is_empty();
        let note = match self.status {
            Status::Failed => Some("Couldn't reach Hacker News search. Check your connection and try again."),
            Status::Ready if empty => Some("Nothing made the front page that day, or the day hasn't started yet."),
            _ => None,
        };
        div()
            .id(SharedString::from(format!("past-{}", self.day)))
            .size_full()
            .overflow_y_scrollbar()
            .child(past_header::header(self, &p))
            .when(self.status == Status::Loading && empty, |el| el.children((0..4).map(|_| PostSkeleton::new(2))))
            .when_some(note, |el, note| el.child(div().px(px(20.)).py(px(16.)).text_sm().text_color(p.muted).child(note)))
            .child(div().p(px(12.)).relative().child(self.width.probe(cx.weak_entity(), |_, _| {})).when(!empty, |el| el.child(masonry(columns, 10., &self.heights, tiles, true))))
    }
}

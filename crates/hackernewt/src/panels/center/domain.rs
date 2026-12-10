//! Stories from one site, like HN's "from?site=" page: newest first or most
//! popular, as masonry cards. Algolia finds them a page at a time; the
//! stories themselves load from the item store like anywhere else.

use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Render, SharedString, Subscription, Task, Window, div, px};
use hn_api::ItemId;
use hn_api::algolia::{SearchHit, SearchQuery, SearchSort, SearchTag};

use super::cards::{self, Shape};
use super::domain_header;
use crate::state::batch::{Changed, on_media};
use crate::state::{AppState, prefs};
use crate::theme::Palette;
use crate::ui::masonry::{Heights, Key, Tile, fit, masonry};
use crate::ui::measure::Width;
use crate::ui::skeleton::PostSkeleton;
use std::collections::HashSet;

const PER_PAGE: u32 = 30;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Loading,
    Ready,
    Failed,
}

pub struct DomainView {
    pub(super) domain: SharedString,
    pub(super) sort: SearchSort,
    /// Stories found so far, in the order Algolia gave them.
    pub(super) ids: Vec<ItemId>,
    /// Those and the replies drawn under them.
    watched: HashSet<ItemId>,
    /// Stories from the site on HN, as Algolia counts them.
    pub(super) total: u64,
    page: u32,
    pages: u32,
    /// The page being fetched (or that failed).
    wanted: u32,
    pub(super) status: Status,
    width: Width,
    heights: Heights,
    _fetch: Option<Task<()>>,
    _subs: Vec<Subscription>,
}

/// Whether `hit` links to `domain` itself or one of its subdomains; URL
/// search also matches the name elsewhere in a link.
fn from_site(hit: &SearchHit, domain: &str) -> bool {
    let host = hit.url.as_deref().and_then(|u| url::Url::parse(u).ok()).and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string()));
    host.is_some_and(|h| h == domain || h.ends_with(&format!(".{domain}")))
}

impl DomainView {
    pub fn new(domain: String, cx: &mut Context<Self>) -> Self {
        let mut subs = Vec::from(on_media(cx));
        subs.push(cx.subscribe(&AppState::items(cx), |this, _, changed: &Changed<ItemId>, cx| {
            if changed.touches(&this.watched) {
                this.watched = cards::ensure(&this.ids, cx);
                cx.notify();
            }
        }));
        subs.push(cx.observe_global::<prefs::Prefs>(|this, cx| this.watched = cards::ensure(&this.ids, cx)));
        let heights = Heights::new(cx, |_, _| {});
        let mut this = Self {
            domain: domain.into(),
            sort: SearchSort::Date,
            ids: Vec::new(),
            watched: HashSet::new(),
            total: 0,
            page: 0,
            pages: 0,
            wanted: 0,
            status: Status::Loading,
            width: Width::default(),
            heights,
            _fetch: None,
            _subs: subs,
        };
        this.load(0, cx);
        this
    }

    /// Fetch result page `page` (0 starts over).
    pub(super) fn load(&mut self, page: u32, cx: &mut Context<Self>) {
        self.status = Status::Loading;
        self.wanted = page;
        let query = SearchQuery::new(self.domain.to_string()).sort(self.sort).tag(SearchTag::Story).in_urls().per_page(PER_PAGE).page(page);
        let search = AppState::hub(cx).search(query);
        self._fetch = Some(cx.spawn(async move |this, cx| {
            let found = search.await;
            let _ = this.update(cx, |this, cx| this.loaded(page, found, cx));
        }));
        cx.notify();
    }

    fn loaded(&mut self, page: u32, found: Option<hn_api::algolia::SearchResponse>, cx: &mut Context<Self>) {
        let Some(found) = found else {
            self.status = Status::Failed;
            cx.notify();
            return;
        };
        if page == 0 {
            self.ids.clear();
        }
        let fresh: Vec<ItemId> = found.hits.iter().filter(|h| from_site(h, &self.domain)).filter_map(SearchHit::id).filter(|id| !self.ids.contains(id)).collect();
        self.ids.extend(fresh);
        (self.total, self.page, self.pages, self.status) = (found.total, page, found.pages, Status::Ready);
        self.watched = cards::ensure(&self.ids, cx);
        cx.notify();
    }

    pub(super) fn set_sort(&mut self, sort: SearchSort, cx: &mut Context<Self>) {
        if self.sort != sort {
            self.sort = sort;
            self.load(0, cx);
        }
    }

    fn has_more(&self) -> bool {
        self.page + 1 < self.pages
    }
}

impl Render for DomainView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let shape = Shape::from_prefs(cx);
        let store = AppState::items(cx).read(cx);
        let tiles: Vec<Tile> = self
            .ids
            .iter()
            .filter_map(|&id| match store.get(id) {
                Some(item) if item.is_visible() => Some(cards::tile("domain", store, item.clone(), shape, &p)),
                Some(_) => None,
                None => Some(Tile::new(Key::Pending(id), 6, PostSkeleton::new(2))),
            })
            .collect();
        let columns = fit(prefs::get(cx).columns, self.width.get() - 24., 10.);
        let (loading, empty) = (self.status == Status::Loading, tiles.is_empty());
        let note = match self.status {
            Status::Failed => Some("Couldn't reach Hacker News search. Check your connection and try again.".to_string()),
            Status::Ready if empty => Some(format!("No stories from {} on Hacker News yet.", self.domain)),
            _ => None,
        };
        let footer = match self.status {
            Status::Failed => Some(domain_header::retry(cx)),
            Status::Ready if self.has_more() => Some(domain_header::more(cx)),
            Status::Loading if !empty => Some(div().text_sm().text_color(p.muted).child("Loading more stories…").into_any_element()),
            _ => None,
        };
        let complete = !self.has_more();
        div()
            .id(SharedString::from(format!("domain-{}", self.domain)))
            .size_full()
            .overflow_y_scrollbar()
            .child(domain_header::header(self, &p, cx))
            .when(loading && empty, |el| el.children((0..4).map(|_| PostSkeleton::new(2))))
            .when_some(note, |el, note| el.child(div().px(px(20.)).py(px(16.)).text_sm().text_color(p.muted).child(note)))
            .child(
                div().p(px(12.)).relative().child(self.width.probe(cx.weak_entity(), |_, _| {})).when(!empty, |el| el.child(masonry(columns, 10., &self.heights, tiles, complete))),
            )
            .when_some(footer, |el, footer| el.child(div().flex().justify_center().pb(px(20.)).child(footer)))
    }
}

impl DomainView {
    /// The next page of stories, under the ones shown.
    pub(super) fn load_more(&mut self, cx: &mut Context<Self>) {
        if self.status != Status::Loading && self.has_more() {
            self.load(self.page + 1, cx);
        }
    }

    /// Fetch the page that failed again.
    pub(super) fn retry(&mut self, cx: &mut Context<Self>) {
        self.load(self.wanted, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(url: &str) -> SearchHit {
        serde_json::from_value(serde_json::json!({ "objectID": "1", "url": url, "created_at_i": 0 })).expect("hit")
    }

    #[test]
    fn keeps_only_links_to_the_site() {
        assert!(from_site(&hit("https://github.com/a/b"), "github.com"));
        assert!(from_site(&hit("https://www.github.com/a"), "github.com"));
        assert!(from_site(&hit("https://gist.github.com/x"), "github.com"));
        assert!(!from_site(&hit("https://example.com/?ref=github.com"), "github.com"));
        assert!(!from_site(&hit("https://notgithub.com/"), "github.com"));
    }
}

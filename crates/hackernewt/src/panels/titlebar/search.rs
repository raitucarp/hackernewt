//! Responsive search over Algolia: debounced as you type, results in a
//! dropdown anchored under the field. Text that names a page outright
//! (`#123`, `@name`, a Hacker News link) offers to open it instead. When
//! search can't run the dropdown says so; offline, it searches this
//! computer's posts (`search_local`). Up and Down highlight a result, Enter
//! opens it, Esc closes; an empty box offers recent searches.

use std::time::Duration;

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Focusable as _, Render, ScrollHandle, Subscription, Task, Window, anchored, deferred, div, px};
use hn_api::algolia::{SearchQuery, SearchResponse};

use super::{search_failed, search_jump, search_results};
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};

pub(super) const DEBOUNCE: Duration = Duration::from_millis(260);

pub struct SearchBox {
    pub(super) input: Entity<InputState>,
    pub(super) results: Option<SearchResponse>,
    /// The request for the results' first page; more pages follow it.
    pub(super) asked: Option<SearchQuery>,
    /// The page the text names outright, opened on Enter.
    pub(super) jump: Option<Route>,
    /// Search couldn't run: offline with nothing here, or it didn't answer.
    pub(super) failed: bool,
    /// The results came from this computer's cache, while offline.
    pub(super) local: bool,
    /// The result picked with the arrow keys, opened on Enter.
    pub(super) selected: Option<usize>,
    pub(super) rows_scroll: ScrollHandle,
    /// Order, kind and time (see `search_header`).
    pub(super) choices: super::search_header::Choices,
    /// Recent searches, newest first.
    pub(super) recent: Vec<String>,
    pub(super) loading: bool,
    pub(super) open: bool,
    pub(super) pending: Option<Task<()>>,
    /// The next page on its way (see `search_more`).
    pub(super) more: Option<Task<()>>,
    _subscriptions: [Subscription; 2],
}

impl SearchBox {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Search stories, comments, people…"));
        let subscription = cx.subscribe_in(&input, window, |this, _, event: &InputEvent, window, cx| match event {
            InputEvent::Change => this.schedule(cx),
            InputEvent::Focus => {
                this.open = this.results.is_some() || this.jump.is_some() || this.failed || this.showing_recent(cx);
                cx.notify();
            }
            InputEvent::PressEnter { .. } => this.run_now(window, cx),
            InputEvent::Blur => {}
        });
        // Back online: run the search that couldn't.
        let online = crate::ui::offline_note::follow(cx, |this: &mut Self, cx| this.retry(cx));
        Self {
            input,
            results: None,
            asked: None,
            jump: None,
            failed: false,
            local: false,
            selected: None,
            rows_scroll: ScrollHandle::new(),
            choices: Default::default(),
            recent: crate::state::recent_searches::load(cx),
            loading: false,
            open: false,
            pending: None,
            more: None,
            _subscriptions: [subscription, online],
        }
    }

    /// Put the caret in the field (Ctrl+K or /).
    pub fn focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.input.read(cx).focus_handle(cx).focus(window, cx);
    }

    /// Fill in `text` and show its results.
    pub fn show(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| input.set_value(text.to_string(), window, cx));
        self.schedule(cx);
    }

    pub(super) fn query(&self, cx: &Context<Self>) -> String {
        self.input.read(cx).value().trim().to_string()
    }

    /// Debounce: dropping the previous task cancels it.
    pub(super) fn schedule(&mut self, cx: &mut Context<Self>) {
        let text = self.query(cx);
        self.jump = crate::util::links::jump(&text);
        self.failed = false;
        self.local = false;
        self.selected = None;
        self.more = None;
        if text.is_empty() || self.jump.is_some() {
            self.pending = None;
            self.results = None;
            self.open = self.jump.is_some() || self.showing_recent(cx);
            self.loading = false;
            cx.notify();
            return;
        }
        let query = self.ask(&text);
        self.asked = Some(query.clone());
        if crate::ui::offline_note::offline(cx) {
            return self.search_here(query, cx);
        }
        self.loading = true;
        let hub = AppState::hub(cx).clone();
        self.pending = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(DEBOUNCE).await;
            let response = hub.search(query).await;
            let _ = this.update(cx, |this, cx| {
                this.loading = false;
                this.failed = response.is_none();
                this.selected = None;
                this.results = response.map(|r| this.arranged(r));
                this.open = true;
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn run_now(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match (self.jump.clone(), self.selected) {
            (Some(route), _) => {
                self.close(cx);
                AppState::go(route, cx);
            }
            (None, Some(ix)) if self.open && self.showing_recent(cx) => self.recall(ix, window, cx),
            (None, Some(ix)) if self.open => self.open_hit(ix, cx),
            _ => {
                self.remember(cx);
                self.schedule(cx);
            }
        }
    }

    /// Run again a search that couldn't run, or that only searched here.
    pub(super) fn retry(&mut self, cx: &mut Context<Self>) {
        if self.failed || self.local {
            self.schedule(cx);
        }
    }

    pub(super) fn close(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        cx.notify();
    }
}

impl Render for SearchBox {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let field = div()
            .h(px(36.))
            .rounded_full()
            .bg(if p.dark { p.surface } else { p.surface_sunken })
            .border_1()
            .border_color(p.border)
            .child(Input::new(&self.input).appearance(false).cleanable(true).prefix(div().pl(px(12.)).child(glyph(AppIcon::Search, 15., p.ember))).h(px(34.)));
        let recent = self.showing_recent(cx);
        let dropdown = (self.open && (self.results.is_some() || self.jump.is_some() || self.failed || recent)).then(|| {
            deferred(
                anchored().snap_to_window_with_margin(px(8.)).child(
                    div()
                        .id("search-dropdown")
                        .occlude()
                        .mt(px(44.))
                        .w(px(640.))
                        .rounded(px(16.))
                        .bg(p.surface)
                        .border_1()
                        .border_color(p.border)
                        .shadow(gradient::elevation(&p))
                        .overflow_hidden()
                        .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close(cx)))
                        .child(match self.jump.clone() {
                            Some(route) => search_jump::render(&route, cx),
                            None if self.failed => search_failed::render(cx),
                            None if recent => super::search_recent::render(self, cx),
                            None => search_results::render(self, cx),
                        }),
                ),
            )
            .with_priority(1)
        });
        div().flex().flex_col().w_full().capture_key_down(cx.listener(Self::on_key)).child(field).children(dropdown)
    }
}

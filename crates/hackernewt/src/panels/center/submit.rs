//! The Submit page: post a link, an Ask HN or a Show HN to Hacker News
//! with the signed-in account, the way the site's own form does. What was
//! typed is checked first (see `state::submit`); the form is drawn by
//! `submit_form`.

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Render, SharedString, Subscription, Window};
use hn_api::StoryList;

use crate::state::submit::{self, Kind, Outcome};
use crate::state::{AppState, Route, account};

pub struct SubmitView {
    pub(super) kind: Kind,
    pub(super) title: Entity<InputState>,
    pub(super) url: Entity<InputState>,
    pub(super) text: Entity<TextareaState>,
    pub(super) sending: bool,
    /// What went wrong last, to show under the form.
    pub(super) problem: Option<SharedString>,
    _subs: Vec<Subscription>,
}

impl SubmitView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let title = cx.new(|cx| InputState::new(window, cx).placeholder("Title"));
        let url = cx.new(|cx| InputState::new(window, cx).placeholder("https://"));
        let text = cx.new(|cx| TextareaState::new(window, cx).auto_grow(4, 14).placeholder("Optional"));
        // Redraw as the title is typed, for its length and prefix.
        let subs = vec![cx.subscribe(&title, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.problem = None;
                cx.notify();
            }
        })];
        Self { kind: Kind::Link, title, url, text, sending: false, problem: None, _subs: subs }
    }

    pub(super) fn choose(&mut self, kind: Kind, cx: &mut Context<Self>) {
        self.kind = kind;
        self.problem = None;
        cx.notify();
    }

    /// The title as typed and as it will be sent.
    pub(super) fn titles(&self, cx: &Context<Self>) -> (String, String) {
        let typed = self.title.read(cx).value().to_string();
        let full = submit::full_title(self.kind, &typed);
        (typed, full)
    }

    pub(super) fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.sending {
            return;
        }
        let (typed, _) = self.titles(cx);
        let (url, text) = (self.url.read(cx).value().to_string(), self.text.read(cx).value().to_string());
        let ready = match submit::check(self.kind, &typed, &url, &text) {
            Ok(ready) => ready,
            Err(problem) => {
                self.problem = Some(problem.into());
                cx.notify();
                return;
            }
        };
        self.sending = true;
        self.problem = None;
        cx.notify();
        let task = account::submit(ready, cx);
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.sending = false;
                match result {
                    Ok(Outcome::Posted) => {
                        this.clear(window, cx);
                        window.push_notification("Submitted. Your story is on New stories.", cx);
                        AppState::go(Route::Feed(StoryList::New), cx);
                    }
                    Ok(Outcome::Existing(id)) => {
                        window.push_notification("Hacker News already has that link; here is its thread.", cx);
                        AppState::go(Route::Item(id), cx);
                    }
                    Err(problem) => this.problem = Some(problem.into()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.title.update(cx, |s, cx| s.set_value("", window, cx));
        self.url.update(cx, |s, cx| s.set_value("", window, cx));
        self.text.update(cx, |s, cx| s.set_value("", window, cx));
    }
}

impl Render for SubmitView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.form(cx)
    }
}

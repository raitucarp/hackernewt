//! Find in a thread (Ctrl+F): search the text of every comment under the
//! post, loading the whole reply tree as it goes, then list each match with
//! the replies that lead to it, folded away on the page or not (see
//! `thread_find_rows`). Enter and Shift+Enter (or F3) jump between matches.
//! The same list shows the comments new since your last visit (see
//! `thread_new`): then it matches by time, not text.

use std::collections::HashMap;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Focusable as _, KeyDownEvent, ListOffset, Subscription, Window, px};
use hn_api::{Item, ItemId};

use super::thread::{Row, ThreadView};
use super::thread_tree::walk;
use crate::state::{AppState, ItemStore};
use crate::util::html;

#[derive(Default)]
pub struct Find {
    /// The search box; `None` while showing new comments.
    pub input: Option<Entity<InputState>>,
    /// Showing the comments posted after this (Unix seconds) instead.
    pub since: Option<i64>,
    /// Showing this person's comments instead: the story's poster.
    pub by: Option<String>,
    /// Showing Best of the thread instead (see `thread_branches`).
    pub best: bool,
    /// What is searched for, lowercase; empty shows the thread as usual.
    pub query: String,
    pub matches: Vec<ItemId>,
    /// The match Enter last jumped to.
    pub current: usize,
    /// Jump to the first match once it is found.
    jump: bool,
    /// Scroll to the current match when next drawn.
    scroll: bool,
    /// Comments loaded and searched, and those still on their way.
    pub searched: usize,
    pub loading: usize,
    /// Each comment's plain text, lowercase, so typing stays quick.
    texts: HashMap<ItemId, String>,
    _sub: Option<Subscription>,
}

impl Find {
    pub(super) fn new(input: Option<Entity<InputState>>, since: Option<i64>, sub: Option<Subscription>) -> Self {
        Find { input, since, jump: since.is_some(), _sub: sub, ..Find::default() }
    }

    /// The comments new since `since`, in reading order.
    pub(super) fn new_since(since: i64) -> Self {
        Self::new(None, Some(since), None)
    }

    /// Whether anything is being looked for.
    pub fn active(&self) -> bool {
        self.since.is_some() || self.by.is_some() || self.best || !self.query.is_empty()
    }

    /// Search what is loaded under `root`; returns the ids to fetch next.
    fn refresh(&mut self, store: &ItemStore, root: &Item) -> Vec<ItemId> {
        let (found, missing) = walk(store, root);
        self.searched = found.len();
        self.loading = missing.len();
        let (texts, query, since, by) = (&mut self.texts, &self.query, self.since, self.by.as_deref());
        let best = self.best.then(|| super::thread_branches::rank(&found));
        self.matches = best.unwrap_or_else(|| {
            found
                .into_iter()
                .filter(|item| item.is_visible())
                .filter(|item| match (since, by) {
                    (Some(since), _) => item.time > since,
                    (_, Some(by)) => item.by.as_deref() == Some(by),
                    _ => texts.entry(item.id).or_insert_with(|| html::plain(item.text.as_deref().unwrap_or_default()).to_ascii_lowercase()).contains(query.as_str()),
                })
                .map(|item| item.id)
                .collect()
        });
        self.current = self.current.min(self.matches.len().saturating_sub(1));
        missing
    }
}

impl ThreadView {
    /// Open the find bar, or focus it again.
    pub fn open_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.find.as_ref().is_some_and(|f| f.input.is_none()) {
            self.find = None;
        }
        if self.find.is_none() {
            let input = cx.new(|cx| InputState::new(window, cx).placeholder("Find in this thread"));
            let sub = cx.subscribe(&input, |this, input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    let query = input.read(cx).value().trim().to_ascii_lowercase();
                    if let Some(find) = this.find.as_mut() {
                        find.query = query;
                        find.current = 0;
                        find.jump = true;
                    }
                    this.sync(None, cx);
                }
            });
            self.find = Some(Find::new(Some(input), None, Some(sub)));
            self.sync(None, cx);
        }
        if let Some(input) = self.find.as_ref().and_then(|f| f.input.as_ref()) {
            input.read(cx).focus_handle(cx).focus(window, cx);
        }
        cx.notify();
    }

    /// Demo mode's `--find`: open the bar with that text in it.
    pub(super) fn demo_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(text) = crate::demo::get(cx).and_then(|d| d.find.clone()) else { return };
        self.open_find(window, cx);
        if let Some(find) = self.find.as_mut() {
            if let Some(input) = &find.input {
                input.update(cx, |input, cx| input.set_value(text.clone(), window, cx));
            }
            find.query = text.to_ascii_lowercase();
            find.jump = true;
        }
        self.sync(None, cx);
    }

    pub fn close_find(&mut self, cx: &mut Context<Self>) {
        if self.find.take().is_some() {
            self.sync(None, cx);
        }
    }

    /// Jump `delta` matches on, wrapping around.
    pub fn step_find(&mut self, delta: isize, cx: &mut Context<Self>) {
        let Some(find) = self.find.as_mut() else { return };
        let count = find.matches.len() as isize;
        if count > 0 {
            find.current = (find.current as isize + delta).rem_euclid(count) as usize;
            self.reveal_match(cx);
        }
    }

    fn reveal_match(&mut self, cx: &mut Context<Self>) {
        if let Some(find) = self.find.as_mut() {
            find.scroll = true;
            cx.notify();
        }
    }

    /// Scroll to the current match, if asked to. Called while drawing, as
    /// rows rebuilt in between would forget an earlier scroll.
    pub(super) fn scroll_to_match(&mut self) {
        let Some(find) = self.find.as_mut().filter(|f| f.scroll) else { return };
        find.scroll = false;
        let Some(id) = find.matches.get(find.current).copied() else { return };
        if let Some(ix) = self.rows.iter().position(|(r, _)| *r == Row::Match(id)) {
            self.list.scroll_to(ListOffset { item_ix: ix, offset_in_item: px(0.) });
            // Marks the list changed too, which scroll_to alone does not.
            self.list.scroll_to_reveal_item(ix);
        }
    }

    /// Search again after the store changed. `None` while nothing is
    /// searched for; otherwise the matches, in reading order.
    pub(super) fn find_matches(&mut self, cx: &mut Context<Self>) -> Option<Vec<ItemId>> {
        let find = self.find.as_mut().filter(|f| f.active())?;
        let store = AppState::items(cx);
        let read = store.read(cx);
        let root = read.get(self.id)?.clone();
        let missing = find.refresh(read, &root);
        self.watched.extend(find.texts.keys().copied().chain(missing.iter().copied()));
        store.update(cx, |store, cx| store.ensure(missing, cx));
        let find = self.find.as_mut()?;
        if find.jump && !find.matches.is_empty() {
            find.jump = false;
            find.scroll = true;
        }
        Some(find.matches.clone())
    }

    /// Esc closes the bar, Enter and F3 jump (Shift goes back). Enter and
    /// Esc only count while typing in the bar.
    pub(super) fn find_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(find) = &self.find else { return };
        // Showing new comments, Esc closes the list as typing would.
        let typing = find.input.as_ref().is_none_or(|input| input.read(cx).focus_handle(cx).is_focused(window));
        let back = if event.keystroke.modifiers.shift { -1 } else { 1 };
        match event.keystroke.key.as_str() {
            "f3" => self.step_find(back, cx),
            "enter" if typing => self.step_find(back, cx),
            "escape" if typing => {
                self.close_find(cx);
                window.dispatch_action(Box::new(crate::keys::FocusReader), cx);
            }
            _ => return,
        }
        cx.stop_propagation();
    }
}

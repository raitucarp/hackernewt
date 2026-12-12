//! The command palette (Ctrl+P, ⌘P on macOS): type a few letters to jump
//! to any page, settings tab, collection, person you follow or loaded
//! story, or to run an action. ↑↓ move, Enter runs, Esc closes.

mod commands;
mod entries;
mod matcher;
mod rows;
mod run;
pub mod tags;

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{
    Context, Entity, EventEmitter, FocusHandle, Focusable as _, KeyDownEvent, Render, ScrollStrategy, Subscription, UniformListScrollHandle, Window, deferred, div, px,
};

pub use commands::Command;
use commands::Entry;

/// Entries run lately, newest first, shown when nothing is typed.
const RECENT: usize = 5;

/// A search the palette hands to the title bar's search box.
pub struct SearchFor(pub String);

gpui_kit::actions!(palette, [NextResult, PrevResult]);

/// Tab and Shift+Tab move through the results; bound inside the query field,
/// which would otherwise take Tab to indent.
pub fn init(cx: &mut gpui_kit::App) {
    cx.bind_keys([gpui_kit::KeyBinding::new("tab", NextResult, Some("Palette > Input")), gpui_kit::KeyBinding::new("shift-tab", PrevResult, Some("Palette > Input"))]);
}

pub struct CommandPalette {
    input: Entity<InputState>,
    pub(super) open: bool,
    pub(super) results: Vec<Entry>,
    pub(super) selected: usize,
    recent: Vec<Entry>,
    pub(super) scroll: UniformListScrollHandle,
    /// Where focus was before opening, to give it back.
    before: Option<FocusHandle>,
    _subscriptions: [Subscription; 2],
}

impl EventEmitter<SearchFor> for CommandPalette {}

impl CommandPalette {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Go to a page, setting, person or story… or type a command"));
        let subscription = cx.subscribe_in(&input, window, |this, _, event: &InputEvent, window, cx| match event {
            InputEvent::Change => this.refresh(cx),
            InputEvent::PressEnter { .. } => this.run(this.selected, window, cx),
            _ => {}
        });
        // Stories load while it is open: keep the list current.
        let items = cx.subscribe(&crate::state::AppState::items(cx), |this, _, _: &crate::state::batch::Changed<hn_api::ItemId>, cx| {
            if this.open {
                let selected = this.selected;
                this.refresh(cx);
                this.selected = selected.min(this.results.len().saturating_sub(1));
            }
        });
        Self {
            input,
            open: false,
            results: Vec::new(),
            selected: 0,
            recent: Vec::new(),
            scroll: UniformListScrollHandle::new(),
            before: None,
            _subscriptions: [subscription, items],
        }
    }

    /// Open with `text` typed in (empty for a fresh start).
    pub fn show(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open {
            self.before = window.focused(cx);
        }
        self.open = true;
        self.input.update(cx, |input, cx| input.set_value(text.to_string(), window, cx));
        self.input.read(cx).focus_handle(cx).focus(window, cx);
        self.refresh(cx);
    }

    pub fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open { self.close(window, cx) } else { self.show("", window, cx) }
    }

    pub(super) fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = false;
        if let Some(focus) = self.before.take() {
            focus.focus(window, cx);
        }
        cx.notify();
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let query = self.input.read(cx).value().to_string();
        self.results = entries::results(&query, &self.recent, cx);
        self.selected = 0;
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        let len = self.results.len();
        if len == 0 {
            return;
        }
        self.selected = (self.selected as isize + by).rem_euclid(len as isize) as usize;
        self.scroll.scroll_to_item(self.selected, ScrollStrategy::Nearest);
        cx.notify();
    }

    pub(super) fn select(&mut self, ix: usize, cx: &mut Context<Self>) {
        if ix != self.selected {
            self.selected = ix;
            cx.notify();
        }
    }

    /// Run row `ix` and close.
    pub(super) fn run(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(entry) = self.results.get(ix).cloned() else { return };
        self.recent.retain(|e| e.command != entry.command);
        if !matches!(entry.command, Command::Search(_)) {
            self.recent.insert(0, entry.clone());
            self.recent.truncate(RECENT);
        }
        self.close(window, cx);
        match &entry.command {
            Command::Search(text) => cx.emit(SearchFor(text.clone())),
            command => run::run(command, cx),
        }
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let handled = match event.keystroke.key.as_str() {
            "escape" => {
                self.close(window, cx);
                true
            }
            "up" => {
                self.step(-1, cx);
                true
            }
            "down" => {
                self.step(1, cx);
                true
            }
            _ => false,
        };
        if handled {
            cx.stop_propagation();
        }
    }
}

impl Render for CommandPalette {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.open {
            return div().into_any_element();
        }
        let p = *crate::theme::Palette::get(cx);
        let field = Input::new(&self.input)
            .appearance(false)
            .cleanable(true)
            .prefix(div().pl(px(14.)).child(crate::ui::icons::glyph(crate::ui::icons::AppIcon::Command, 16., p.ember)))
            .h(px(48.));
        let card = div()
            .id("command-palette")
            .occlude()
            .w(px(640.))
            .mt(px(96.))
            .flex()
            .flex_col()
            .rounded(px(18.))
            .bg(p.surface)
            .border_1()
            .border_color(p.border)
            .shadow(crate::theme::gradient::elevation(&p))
            .overflow_hidden()
            .key_context("Palette")
            .on_action(cx.listener(|this, _: &NextResult, _, cx| this.step(1, cx)))
            .on_action(cx.listener(|this, _: &PrevResult, _, cx| this.step(-1, cx)))
            .capture_key_down(cx.listener(Self::on_key))
            .on_mouse_down_out(cx.listener(|this, _, window, cx| this.close(window, cx)))
            .child(div().border_b_1().border_color(p.hairline).child(field))
            .child(rows::list(self, cx))
            .child(rows::footer(self.results.len(), &p));
        deferred(div().absolute().inset_0().flex().justify_center().items_start().bg(crate::theme::gradient::with_alpha(gpui_kit::black(), 0.32)).child(card))
            .with_priority(2)
            .into_any_element()
    }
}

//! Highlights: the passages you saved from comments and articles, newest
//! first, each with its note. A field finds them by their words, their
//! note, who wrote them or their story; "Copy all as Markdown" takes them
//! elsewhere, and "Keep in a folder…" writes them as files for a notes app
//! (see `highlights_folder`). Over them, Revisit brings back an older
//! passage each day (see `highlights_revisit`), and tags sort them (see
//! `highlights_tags`).

#[path = "highlight_card.rs"]
mod card;
#[path = "highlights_folder.rs"]
mod folder;
#[path = "highlights_readwise.rs"]
mod readwise;
#[path = "highlights_revisit.rs"]
mod revisit;
#[path = "highlights_tags.rs"]
mod tags;

use gpui_kit::component::Sizable as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, Render, ScrollHandle, Subscription, Window, div, px};

use crate::state::highlights::{self, Highlight};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;

pub struct HighlightsView {
    find: Entity<InputState>,
    scroll: ScrollHandle,
    /// The tag the list is narrowed to.
    tag: Option<String>,
    _subs: Vec<Subscription>,
}

impl HighlightsView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let find = cx.new(|cx| InputState::new(window, cx).placeholder("Find in highlights"));
        let subs = vec![cx.subscribe(&find, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })];
        Self { find, scroll: ScrollHandle::new(), tag: None, _subs: subs }
    }
}

/// Whether `h` has every word of `query` in its passage, note, author or story.
fn fits(h: &Highlight, query: &str) -> bool {
    let hay = format!("{} {} {} {}", h.quote, h.note, h.by, h.title).to_lowercase();
    query.to_lowercase().split_whitespace().all(|w| hay.contains(w))
}

/// Every highlight as Markdown quotes, newest first.
pub fn markdown(all: &[Highlight]) -> String {
    all.iter().map(card::markdown).collect::<Vec<_>>().join("\n\n---\n\n")
}

fn header(count: usize, p: &Palette, cx: &gpui_kit::App) -> AnyElement {
    let badge = div().size(px(56.)).flex_none().flex().items_center().justify_center().rounded(px(16.)).bg(gradient::accent_soft(p, 135., 0.22)).child(glyph(
        AppIcon::Highlight,
        26.,
        p.ember,
    ));
    let said = match count {
        0 => "Nothing highlighted yet".to_string(),
        1 => "1 passage".to_string(),
        n => format!("{n} passages"),
    };
    let title = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(div().text_xl().font_weight(gpui_kit::FontWeight::EXTRA_BOLD).text_color(p.text).child("Highlights"))
        .child(div().text_sm().text_color(p.muted).child(said))
        .child(div().text_xs().text_color(p.subtle).child("Passages you kept from comments and articles, with your notes."));
    let copy = pill("highlights-copy-all", "Copy all as Markdown", AppIcon::Copy, false, p).on_click(|_, window, cx| {
        let text = markdown(highlights::list(cx));
        crate::ui::item_menu::copy(text, "your highlights", window, cx);
    });
    div()
        .flex()
        .items_center()
        .gap(px(14.))
        .px(px(20.))
        .pt(px(18.))
        .pb(px(14.))
        .border_b_1()
        .border_color(p.hairline)
        .child(badge)
        .child(title)
        .when(count > 0, |el| el.child(copy).child(readwise::button(p)))
        .child(folder::button(p, cx))
        .into_any_element()
}

fn empty(p: &Palette) -> AnyElement {
    div()
        .px(px(20.))
        .py(px(16.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .text_sm()
        .text_color(p.muted)
        .child("Keep a passage that made you think, with a note on why.")
        .child("Right-click a comment and choose Highlight a passage…, or click Highlight over an article you read here.")
        .into_any_element()
}

impl Render for HighlightsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.tag = crate::panels::palette::tags::take(crate::panels::palette::tags::Page::Highlights, cx).or(self.tag.take());
        let p = *Palette::get(cx);
        let all = highlights::list(cx).to_vec();
        let all = all.as_slice();
        let query = self.find.read(cx).value().to_string();
        let shown: Vec<AnyElement> = all.iter().filter(|h| fits(h, &query) && tags::fits(h, self.tag.as_deref())).map(|h| card::card(h, &p)).collect();
        let tag_bar = tags::bar(self, all, &p, cx);
        let none_found = shown.is_empty() && !all.is_empty();
        let list = div()
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .max_w(px(820.))
            .when(query.trim().is_empty(), |el| el.children(revisit::card(all, &p, cx)))
            .when(!all.is_empty(), |el| el.child(div().max_w(px(360.)).child(Input::new(&self.find).small())))
            .children(tag_bar)
            .when(none_found, |el| el.child(div().text_sm().text_color(p.muted).child("No highlight has those words.")))
            .children(shown);
        let body = div().child(header(all.len(), &p, cx)).when(all.is_empty(), |el| el.child(empty(&p))).child(list);
        div()
            .size_full()
            .relative()
            .child(div().id("highlights").size_full().overflow_y_scroll().track_scroll(&self.scroll).child(body))
            .child(crate::ui::scrollbar::overlay("highlights-scrollbar", &self.scroll))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_by_every_word() {
        let h = Highlight {
            id: 1,
            item: 2,
            by: "ann".into(),
            title: "SQLite tips".into(),
            quote: "Use WAL mode.".into(),
            note: "try at work".into(),
            added: 0,
            article: false,
            tags: Vec::new(),
        };
        assert!(fits(&h, "wal WORK"));
        assert!(fits(&h, "ann sqlite"));
        assert!(!fits(&h, "postgres"));
    }
}

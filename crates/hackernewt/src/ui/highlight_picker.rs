//! "Highlight a passage…": a dialog listing the sentences of a comment or
//! an article. Clicking sentences picks the passage (in order; a gap
//! becomes "…"), a field takes an optional note, and Save keeps it on the
//! Highlights page (see `state::highlights`).

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{App, SharedString, Window, div, px};
use hn_api::ItemId;

use crate::state::highlights;
use crate::theme::{Palette, gradient};
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

/// Where the passage comes from.
pub struct Source {
    pub item: ItemId,
    pub by: String,
    pub title: String,
    pub text: String,
    pub article: bool,
}

/// The picked sentences as one passage: a gap between them becomes "…".
pub fn passage(sentences: &[String], picked: &BTreeSet<usize>) -> String {
    let mut out = String::new();
    let mut last: Option<usize> = None;
    for &i in picked {
        if let Some(prev) = last {
            out.push_str(if i == prev + 1 { " " } else { " … " });
        }
        out.push_str(&sentences[i]);
        last = Some(i);
    }
    out
}

/// Pick a passage of a comment's (or a text post's) text.
pub fn for_item(item: &hn_api::Item, window: &mut Window, cx: &mut App) {
    let story = crate::state::AppState::items(cx).read(cx).story_of(item.id).and_then(|s| s.title.clone());
    let title = story.or_else(|| item.title.clone()).unwrap_or_else(|| "A comment".to_string());
    let text = crate::util::html::plain(item.text.as_deref().unwrap_or_default());
    open(Source { item: item.id, by: item.author().to_string(), title, text, article: false }, window, cx);
}

pub fn open(source: Source, window: &mut Window, cx: &mut App) {
    let sentences = Rc::new(highlights::sentences(&source.text));
    let picked: Rc<RefCell<BTreeSet<usize>>> = Rc::default();
    let note = cx.new(|cx| InputState::new(window, cx).placeholder("A note, if you like"));
    let source = Rc::new(source);
    window.open_dialog(cx, move |dialog, _, cx| {
        let p = *Palette::get(cx);
        let chosen = picked.borrow().clone();
        let rows = sentences.iter().enumerate().map(|(i, s)| {
            let (picked, on) = (picked.clone(), chosen.contains(&i));
            div()
                .id(SharedString::from(format!("hl-sentence-{i}")))
                .px(px(10.))
                .py(px(6.))
                .rounded(px(8.))
                .text_sm()
                .cursor_pointer()
                .text_color(p.text)
                .when(on, |el| el.bg(gradient::with_alpha(p.amber, 0.2)).border_l_2().border_color(p.amber))
                .when(!on, |el| el.hover(|el| el.bg(p.surface_hover)))
                .on_click(move |_, window, _| {
                    let mut set = picked.borrow_mut();
                    if !set.remove(&i) {
                        set.insert(i);
                    }
                    window.refresh();
                })
                .child(s.clone())
        });
        let list = div().id("hl-sentences").max_h(px(380.)).overflow_y_scroll().flex().flex_col().gap(px(2.)).children(rows);
        let hint = if chosen.is_empty() {
            "Click the sentences to keep".to_string()
        } else {
            format!("{} picked", chosen.len())
        };
        let (save_note, save_picked, save_sentences, save_source) = (note.clone(), picked.clone(), sentences.clone(), source.clone());
        let save = pill("hl-save", "Save highlight", AppIcon::Check, true, &p).when(chosen.is_empty(), |el| el.opacity(0.45).cursor_default()).on_click(move |_, window, cx| {
            let quote = passage(&save_sentences, &save_picked.borrow());
            if quote.is_empty() {
                return;
            }
            let note = save_note.read(cx).value().to_string();
            let s = &save_source;
            let said = highlights::add(s.item, &s.by, &s.title, &quote, &note, s.article, cx);
            window.close_dialog(cx);
            window.push_notification(said, cx);
        });
        let title = if source.article { "Highlight a passage of the article" } else { "Highlight a passage" };
        dialog
            .title(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).child(title))
            .w(px(620.))
            .child(div().flex().flex_col().gap(px(10.)).child(div().text_xs().text_color(p.subtle).child(hint)).child(list).child(Input::new(&note)))
            .footer(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.))
                    .child(pill("hl-cancel", "Cancel", AppIcon::WinClose, false, &p).on_click(|_, window, cx| window.close_dialog(cx)))
                    .child(save),
            )
    });
}

#[cfg(test)]
mod tests {
    use super::passage;

    #[test]
    fn gaps_become_an_ellipsis() {
        let s: Vec<String> = ["A.", "B.", "C.", "D."].iter().map(|s| s.to_string()).collect();
        assert_eq!(passage(&s, &[0, 1, 3].into_iter().collect()), "A. B. … D.");
        assert_eq!(passage(&s, &Default::default()), "");
    }
}

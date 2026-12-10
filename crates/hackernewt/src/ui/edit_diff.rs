//! What changed in an edited comment: a dialog with the text as it is
//! now, words taken out struck through and words put in marked.

use gpui_kit::component::WindowExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{App, HighlightStyle, SharedString, StrikethroughStyle, StyledText, Window, div, px};
use hn_api::ItemId;

use crate::state::{AppState, edits};
use crate::theme::{Palette, gradient};
use crate::util::diff::{self, Piece};
use crate::util::{html, time};

/// The diff as one text with its runs styled.
fn styled(before: &str, after: &str, p: &Palette) -> StyledText {
    let removed = HighlightStyle { color: Some(p.rose), strikethrough: Some(StrikethroughStyle { thickness: px(1.), color: Some(p.rose) }), ..Default::default() };
    let added = HighlightStyle { color: Some(p.text), background_color: Some(gradient::with_alpha(p.lagoon, 0.28)), ..Default::default() };
    let (mut text, mut runs) = (String::new(), Vec::new());
    for piece in diff::words(before, after) {
        let (part, style) = match piece {
            Piece::Same(t) => (t, None),
            // The line breaks after removed words would push what replaced
            // them onto a line of their own; one space is enough.
            Piece::Removed(t) if t.ends_with(char::is_whitespace) => (format!("{} ", t.trim_end()), Some(removed)),
            Piece::Removed(t) => (t, Some(removed)),
            Piece::Added(t) => (t, Some(added)),
        };
        let start = text.len();
        text.push_str(&part);
        if let Some(style) = style {
            runs.push((start..text.len(), style));
        }
    }
    StyledText::new(SharedString::from(text)).with_highlights(runs)
}

/// Open the dialog for comment `id`.
pub fn open(id: ItemId, window: &mut Window, cx: &mut App) {
    let Some(edit) = edits::get(id, cx) else { return };
    let Some(item) = AppState::items(cx).read(cx).get(id).cloned() else { return };
    let (before, after) = (html::plain(&edit.before), html::plain(item.text.as_deref().unwrap_or_default()));
    let title = format!("{} edited this comment", item.author());
    let note = format!("HackerNewt noticed the change {}. Struck through: taken out. Marked: put in.", time::ago_phrase(edit.seen));
    window.open_dialog(cx, move |dialog, _, cx| {
        let p = *Palette::get(cx);
        dialog.title(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).child(title.clone())).w(px(620.)).child(
            div().flex().flex_col().gap(px(10.)).child(div().text_xs().text_color(p.subtle).child(note.clone())).child(
                div().id("edit-diff").max_h(px(420.)).overflow_y_scroll().text_sm().text_color(p.muted).line_height(gpui_kit::relative(1.6)).child(styled(&before, &after, &p)),
            ),
        )
    });
}

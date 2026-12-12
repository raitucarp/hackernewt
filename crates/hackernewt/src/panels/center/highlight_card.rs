//! One highlight on the Highlights page: the passage, your note, where it
//! is from, its tags, and Open, Note…, Tags…, Copy and Remove (with Undo).

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, SharedString, div, px};
use hn_api::endpoints;

use crate::state::highlights::{self, Highlight};
use crate::state::{AppState, Route};
use crate::theme::{Palette, gradient};
use crate::ui::icons::{AppIcon, glyph};
use crate::ui::pill::pill;

/// `h` as a Markdown quote, credited, linking to its comment or story.
pub fn markdown(h: &Highlight) -> String {
    let quote: Vec<String> = h.quote.lines().map(|l| format!("> {l}")).collect();
    let from = if h.article {
        format!("{}, in [{}]({})", h.by, h.title, endpoints::item_web(h.item))
    } else {
        format!("{}, on [{}]({})", h.by, h.title, endpoints::item_web(h.item))
    };
    let note = if h.note.is_empty() { String::new() } else { format!("\n\n{}", h.note) };
    let tags: String = h.tags.iter().map(|t| format!(" #{}", t.replace(' ', "-"))).collect();
    let tags = if tags.is_empty() { tags } else { format!("\n\nTags:{tags}") };
    format!("{}\n>\n> — {from}{note}{tags}", quote.join("\n"))
}

fn edit_note(h: &Highlight, window: &mut gpui_kit::Window, cx: &mut gpui_kit::App) {
    let id = h.id;
    crate::ui::name_prompt::ask("Your note on this passage", &h.note, "Why it matters to you", "Save note", move |note, _, cx| highlights::set_note(id, &note, cx), window, cx);
}

pub fn card(h: &Highlight, p: &Palette) -> AnyElement {
    let id = h.id;
    let quote = div().pl(px(14.)).border_l_2().border_color(p.amber).text_base().line_height(px(24.)).text_color(p.text).child(h.quote.clone());
    let note = (!h.note.is_empty()).then(|| {
        div()
            .flex()
            .items_start()
            .gap(px(8.))
            .px(px(12.))
            .py(px(8.))
            .rounded(px(10.))
            .bg(gradient::with_alpha(p.amber, 0.08))
            .text_sm()
            .text_color(p.muted)
            .child(glyph(AppIcon::Pencil, 13., p.amber).mt(px(3.)))
            .child(h.note.clone())
    });
    let what = if h.article { "From the article of" } else { "By" };
    let source = if h.article { format!("{what} {}", h.title) } else { format!("{what} {} · on {}", h.by, h.title) };
    let from = div().flex_1().min_w_0().truncate().text_xs().text_color(p.subtle).child(format!("{source} · {}", crate::util::time::ago_phrase(h.added)));
    let (item, kept, text, tagged) = (h.item, h.clone(), markdown(h), h.clone());
    let actions = div()
        .flex()
        .gap(px(6.))
        .child(pill(SharedString::from(format!("hl-open-{id}")), "Open", AppIcon::Thread, false, p).on_click(move |_, _, cx| AppState::go(Route::Item(item), cx)))
        .child(pill(SharedString::from(format!("hl-note-{id}")), "Note…", AppIcon::Pencil, false, p).on_click(move |_, window, cx| edit_note(&kept, window, cx)))
        .child(pill(SharedString::from(format!("hl-tags-{id}")), "Tags…", AppIcon::Tag, false, p).on_click(move |_, window, cx| super::tags::edit(&tagged, window, cx)))
        .child(
            pill(SharedString::from(format!("hl-copy-{id}")), "Copy", AppIcon::Copy, false, p)
                .on_click(move |_, window, cx| crate::ui::item_menu::copy(text.clone(), "the highlight", window, cx)),
        )
        .child(pill(SharedString::from(format!("hl-remove-{id}")), "Remove", AppIcon::Close, false, p).on_click(move |_, window, cx| {
            if let Some(gone) = highlights::remove(id, cx) {
                let back = std::cell::Cell::new(Some(gone));
                crate::ui::undo::offer("Highlight removed", move |_, cx| back.take().into_iter().for_each(|g| highlights::restore(g, cx)), window, cx);
            }
        }));
    div()
        .id(SharedString::from(format!("hl-{id}")))
        .flex()
        .flex_col()
        .gap(px(12.))
        .p(px(16.))
        .rounded(px(14.))
        .border_1()
        .border_color(p.border)
        .bg(gradient::panel(p, 160.))
        .child(quote)
        .children(note)
        .child(div().flex().flex_wrap().items_center().gap(px(10.)).child(from).child(super::tags::labels(h, p)).child(actions))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_credits_the_passage() {
        let mut h =
            Highlight { id: 1, item: 8863, by: "pg".into(), title: "Dropbox".into(), quote: "One.\nTwo.".into(), note: String::new(), added: 0, article: false, tags: Vec::new() };
        let web = endpoints::item_web(8863);
        assert_eq!(markdown(&h), format!("> One.\n> Two.\n>\n> — pg, on [Dropbox]({web})"));
        h.note = "Why".into();
        assert!(markdown(&h).ends_with("\n\nWhy"));
        h.tags = vec!["sync".into(), "open source".into()];
        assert!(markdown(&h).ends_with("\n\nWhy\n\nTags: #sync #open-source"));
    }
}

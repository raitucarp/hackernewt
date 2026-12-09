//! What the search text asks for: its words, and `by:name` to search one
//! person's stories and comments. The results' header shows the name as a
//! chip whose × takes it out of the text.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Window, div, px};

use super::search::SearchBox;
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};

/// The search text split into words and an author.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Words {
    pub text: String,
    pub author: Option<String>,
}

/// The name in a `by:name` word, if it is one. Names are letters, digits,
/// `-` and `_`, as on Hacker News.
fn author(word: &str) -> Option<&str> {
    let name = word.get(..3).filter(|by| by.eq_ignore_ascii_case("by:")).map(|_| &word[3..])?;
    Some(name).filter(|name| name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
}

/// Split `by:name` out of `text`; the last one wins. A bare `by:` (still
/// being typed) is dropped.
pub fn parse(text: &str) -> Words {
    let mut words = Words::default();
    let mut kept = Vec::new();
    for word in text.split_whitespace() {
        match author(word) {
            Some("") => {}
            Some(name) => words.author = Some(name.to_string()),
            None => kept.push(word),
        }
    }
    words.text = kept.join(" ");
    words
}

/// `text` without its `by:name` words.
pub fn without_author(text: &str) -> String {
    text.split_whitespace().filter(|word| author(word).is_none()).collect::<Vec<_>>().join(" ")
}

impl SearchBox {
    /// Take `by:name` out of the text and search again.
    fn drop_author(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = without_author(&self.query(cx));
        self.input.update(cx, |input, cx| input.set_value(text, window, cx));
        self.schedule(cx);
    }
}

/// The "by name ×" chip for the results' header, while searching one person.
pub(super) fn chip(search: &SearchBox, p: &Palette, cx: &mut Context<SearchBox>) -> Option<AnyElement> {
    let name = search.asked.as_ref()?.author.clone()?;
    let close = div()
        .id("search-author-clear")
        .rounded_full()
        .p(px(2.))
        .cursor_pointer()
        .hover(|el| el.bg(p.surface_hover))
        .on_click(cx.listener(|this, _, window, cx| this.drop_author(window, cx)))
        .child(glyph(AppIcon::WinClose, 10., p.muted));
    let chip = div()
        .id("search-author")
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .pl(px(8.))
        .pr(px(3.))
        .py(px(2.))
        .rounded_full()
        .border_1()
        .border_color(p.border)
        .text_xs()
        .text_color(p.text)
        .child(glyph(AppIcon::User, 11., p.ember))
        .child(format!("by {name}"))
        .child(close);
    Some(chip.into_any_element())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn by_names_an_author() {
        assert_eq!(parse("by:pg rust"), Words { text: "rust".into(), author: Some("pg".into()) });
        assert_eq!(parse("rust BY:dang_x lisp"), Words { text: "rust lisp".into(), author: Some("dang_x".into()) });
        assert_eq!(parse("by:pg"), Words { text: String::new(), author: Some("pg".into()) });
        assert_eq!(parse("rust by:"), Words { text: "rust".into(), author: None });
        // Not a name: kept as words.
        assert_eq!(parse("by:a.b nearby:x"), Words { text: "by:a.b nearby:x".into(), author: None });
        assert_eq!(without_author("by:pg rust  by:x"), "rust");
    }
}

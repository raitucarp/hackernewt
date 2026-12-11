//! A collection as one book: every story in it, with its loaded comments,
//! in a single PDF (or web page, when no browser can print), a list of
//! contents first and, printed, each story on a new page. Comments still
//! loading are fetched for a second save, as for one thread.

use gpui_kit::{App, Window};
use hn_api::ItemId;
use html_escape::encode_text as text;

use super::thread_html::{self, STYLE};
use crate::state::{AppState, ItemStore};
use crate::util::format::noun;

/// The book: its page, how many stories it holds, and what's still to load.
pub struct Book {
    pub html: String,
    pub stories: usize,
    pub missing: Vec<ItemId>,
}

/// `ids` in order, under `title`, saved on `day`.
pub fn book(store: &ItemStore, ids: &[ItemId], title: &str, day: &str) -> Book {
    let (mut contents, mut body, mut missing, mut stories) = (String::new(), String::new(), Vec::new(), 0);
    for id in ids {
        let Some(root) = store.get(*id).filter(|r| r.is_visible()) else {
            missing.push(*id);
            continue;
        };
        let page = thread_html::page(store, root);
        missing.extend(page.missing);
        // The thread's own page, without its document around it.
        let inner = page.html.split_once("<main>").and_then(|(_, rest)| rest.split_once("</main>")).map_or("", |(inner, _)| inner);
        let replies = format!("{} {}", page.replies, noun(page.replies, "comment", "comments"));
        contents.push_str(&format!("<li><a href=\"#s{id}\">{}</a> <span class=\"meta\">· {replies}</span></li>", text(root.title())));
        body.push_str(&format!("<section id=\"s{id}\">{inner}</section>"));
        stories += 1;
    }
    let head = format!("<title>{}</title><style>{STYLE}\nsection{{margin-top:56px}}@media print{{section{{break-before:page;margin-top:0}}}}</style>", text(title));
    let cover = format!("<h1>{}</h1><p class=\"meta\">{stories} {} · {day}</p><ol>{contents}</ol>", text(title), noun(stories, "story", "stories"));
    let html = format!(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\">{head}</head><body><main>{cover}{body}</main></body></html>\n"
    );
    Book { html, stories, missing }
}

/// Save `ids` as a book called `title`, as a PDF when a browser can print.
pub fn save(title: String, ids: Vec<ItemId>, window: &mut Window, cx: &mut App) {
    let day = crate::util::time::day(hn_cache::now());
    let Book { html, stories, missing } = book(AppState::items(cx).read(cx), &ids, &title, &day);
    let left = missing.len();
    if left > 0 {
        AppState::items(cx).update(cx, |store, cx| store.ensure(missing, cx));
    }
    let said = move |wrote: Result<(), String>, name: String, fell_back: bool| {
        let what = format!("{stories} {}{}", noun(stories, "story", "stories"), thread_html::fallback(fell_back));
        match (wrote, left) {
            (Err(err), _) => format!("Could not write {name}: {err}"),
            (Ok(()), 0) => format!("Saved {what} to {name}"),
            (Ok(()), _) => format!("Saved {what} to {name}; some comments are still loading, save again in a moment for all of them"),
        }
    };
    thread_html::export(&title, html, true, said, window, cx);
}

#[cfg(test)]
mod tests {
    use super::*;
    use hn_api::{Item, ItemKind};

    #[test]
    fn lists_the_stories_then_each_thread() {
        let story = |id, title: &str| Item { id, kind: ItemKind::Story, title: Some(title.into()), by: Some("ferro".into()), ..Item::default() };
        let mut store = ItemStore::default();
        store.insert_for_test([story(1, "First"), story(2, "Second & last")]);
        let made = book(&store, &[1, 2, 3], "Read later", "Dec 11");
        assert_eq!((made.stories, made.missing.as_slice()), (2, &[3][..]));
        assert!(made.html.contains("<li><a href=\"#s2\">Second &amp; last</a>"));
        assert!(made.html.find("id=\"s1\"").unwrap() < made.html.find("id=\"s2\"").unwrap());
        assert_eq!(made.html.matches("<main>").count(), 1);
    }
}

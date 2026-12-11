//! A whole thread as one web page, to keep or send: the post with its link
//! and counts, then every loaded reply nested under the one it answers,
//! in a page that reads well in any browser, light or dark, with no
//! connection. Replies that haven't loaded are fetched for a second save.
//! Or the same page printed to PDF (see `util::print_pdf`).

use std::path::PathBuf;

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Window};
use hn_api::{Item, ItemId, endpoints};
use html_escape::{encode_double_quoted_attribute as attr, encode_text as text};

use crate::state::{AppState, ItemStore};
use crate::util::{format, time};

pub(crate) const STYLE: &str = "body{margin:0;background:#faf8f5;color:#1f1d1a;font:16px/1.55 Georgia,Charter,serif}\
main{max-width:760px;margin:0 auto;padding:40px 20px}h1{font:600 26px/1.3 system-ui,sans-serif;margin:0 0 6px}\
a{color:#b4501f}.meta,.by{font:13px system-ui,sans-serif;color:#77706a}.post{border-bottom:1px solid #e3ddd5;padding-bottom:18px}\
.c{border-left:2px solid #e3ddd5;padding:2px 0 2px 14px;margin:14px 0}.gone{color:#77706a;font-style:italic}\
pre{overflow-x:auto;background:#f0ebe4;padding:10px;border-radius:6px;font-size:14px}\
@page{margin:16mm}@media print{.c{break-inside:avoid}}\n@media screen and (prefers-color-scheme:dark){body{background:#161514;color:#e8e4de}a{color:#f08a5d}.c,.post{border-color:#34312d}pre{background:#24221f}}";

/// The page, how many replies it holds, and those still to load.
pub struct Page {
    pub html: String,
    pub replies: usize,
    pub missing: Vec<ItemId>,
}

fn head(root: &Item, out: &mut String) {
    let title = root.title.clone().filter(|t| !t.is_empty()).unwrap_or_else(|| format!("Comment by {}", root.author()));
    let link = root.url.as_deref().map_or(text(&title).to_string(), |url| format!("<a href=\"{}\">{}</a>", attr(url), text(&title)));
    let points = if root.title.is_some() {
        format!("{} {} · ", root.score, format::noun(root.score.max(0) as usize, "point", "points"))
    } else {
        String::new()
    };
    let hn = attr(&endpoints::item_web(root.id)).to_string();
    out.push_str("<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\">");
    out.push_str(&format!("<title>{}</title><style>{STYLE}</style></head><body><main><div class=\"post\"><h1>{link}</h1>", text(&title)));
    out.push_str(&format!("<p class=\"meta\">{points}by {} · {} · <a href=\"{hn}\">on Hacker News</a></p>", text(root.author()), time::day(root.time)));
    if let Some(body) = root.text.as_deref().filter(|t| !t.is_empty()) {
        out.push_str(&format!("<div>{body}</div>"));
    }
    out.push_str("</div>");
}

/// `id` and its replies, nested, into `out`.
fn reply(store: &ItemStore, id: ItemId, page: &mut Page) {
    let Some(item) = store.get(id) else {
        page.missing.push(id);
        return;
    };
    if item.is_visible() {
        page.replies += 1;
        let link = attr(&endpoints::item_web(id)).to_string();
        page.html.push_str(&format!("<div class=\"c\"><p class=\"by\"><b>{}</b> · <a href=\"{link}\">{}</a></p>", text(item.author()), time::day(item.time)));
        page.html.push_str(&format!("<div>{}</div>", item.text.as_deref().unwrap_or_default()));
    } else {
        page.html.push_str("<div class=\"c\"><p class=\"gone\">(deleted)</p>");
    }
    for kid in &item.kids {
        reply(store, *kid, page);
    }
    page.html.push_str("</div>");
}

/// `root` and every loaded reply under it, as a page.
pub fn page(store: &ItemStore, root: &Item) -> Page {
    let mut page = Page { html: String::new(), replies: 0, missing: Vec::new() };
    head(root, &mut page.html);
    for kid in &root.kids {
        reply(store, *kid, &mut page);
    }
    page.html.push_str("</main></body></html>\n");
    page
}

/// A file name from a title, without characters file systems refuse.
fn file_name(title: &str, ext: &str) -> String {
    const BAD: &[char] = &['\\', '/', ':', '*', '?', '"', '<', '>', '|'];
    let clean: String = title.chars().map(|c| if BAD.contains(&c) { '-' } else { c }).take(80).collect();
    format!("{}.{ext}", clean.trim())
}

/// What a save says when a PDF was asked for but no browser could print.
pub(crate) fn fallback(fell_back: bool) -> &'static str {
    if fell_back { " (as a web page: no Edge or Chrome to print a PDF with)" } else { "" }
}

/// Ask where to save `html` (named after `title`), write it as a web page
/// or printed to PDF, then show what `said` makes of the outcome, the
/// file's name, and whether a PDF fell back to a web page.
pub(crate) fn export(title: &str, html: String, pdf: bool, said: impl FnOnce(Result<(), String>, String, bool) -> String + 'static, window: &mut Window, cx: &mut App) {
    let home = std::env::home_dir().unwrap_or_default();
    let dir: PathBuf = Some(home.join("Documents")).filter(|d| d.is_dir()).unwrap_or(home);
    let printer = pdf.then(crate::util::print_pdf::printer);
    // No browser that prints: save the web page instead, and say so.
    let ext = if matches!(printer, Some(Some(_))) { "pdf" } else { "html" };
    let picked = cx.prompt_for_new_path(&dir, Some(&file_name(title, ext)));
    let handle = window.window_handle();
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(path))) = picked.await else { return };
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let fell_back = printer == Some(None);
        let wrote = match printer {
            Some(Some(browser)) => cx.background_executor().spawn(async move { crate::util::print_pdf::print(&browser, &html, &path) }).await,
            _ => std::fs::write(&path, html).map_err(|e| e.to_string()),
        };
        let said = said(wrote, name, fell_back);
        let _ = handle.update(cx, |_, window, cx| window.push_notification(said, cx));
    })
    .detach();
}

/// Ask where to save `id`'s thread, write it (as a web page, or printed
/// to PDF), and say how much it held.
pub fn save(id: ItemId, pdf: bool, window: &mut Window, cx: &mut App) {
    let store = AppState::items(cx).read(cx);
    let Some(root) = store.get(id).cloned() else { return };
    let Page { html, replies, missing } = page(store, &root);
    let left = missing.len();
    if left > 0 {
        AppState::items(cx).update(cx, |store, cx| store.ensure(missing, cx));
    }
    let title = root.title.clone().unwrap_or_else(|| "Hacker News thread".into());
    let said = move |wrote: Result<(), String>, name: String, fell_back: bool| {
        let noun = format!("{}{}", format::noun(replies, "reply", "replies"), fallback(fell_back));
        match (wrote, left) {
            (Err(err), _) => format!("Could not write {name}: {err}"),
            (Ok(()), 0) => format!("Saved the thread with {replies} {noun} to {name}"),
            (Ok(()), n) => format!("Saved {replies} {noun} to {name}; {n} more are loading, save again in a moment for all of them"),
        }
    };
    export(&title, html, pdf, said, window, cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nests_replies_and_escapes_names() {
        let mut store = ItemStore::default();
        let reply = |id, parent, by: &str, kids: &[ItemId]| Item {
            id,
            parent: Some(parent),
            by: Some(by.into()),
            text: Some(format!("<p>Hi from {by}")),
            kids: kids.to_vec(),
            ..Item::default()
        };
        store.insert_for_test([reply(2, 1, "ann", &[3]), reply(3, 2, "bo", &[])]);
        let root = Item { id: 1, by: Some("pg".into()), title: Some("Fish & <chips>".into()), url: Some("https://e.com/?a=1&b=2".into()), kids: vec![2, 9], ..Item::default() };
        let page = page(&store, &root);
        assert_eq!((page.replies, page.missing), (2, vec![9]));
        assert!(page.html.contains("<title>Fish &amp; &lt;chips&gt;</title>"), "{}", page.html);
        assert!(page.html.contains("href=\"https://e.com/?a=1&amp;b=2\""), "{}", page.html);
        let (ann, bo) = (page.html.find("<b>ann</b>").unwrap(), page.html.find("<b>bo</b>").unwrap());
        assert!(ann < bo && page.html[ann..bo].matches("</div>").count() == 1, "bo sits inside ann's reply");
        assert_eq!(file_name("Show HN: a/b?", "html"), "Show HN- a-b-.html");
    }
}

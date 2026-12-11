//! A collection, or one thread, as an EPUB e-book, for a reader app or
//! device (a thread from the item menu's Save thread ▸): a contents
//! page, then one chapter per story with its link, its text and every
//! loaded comment nested under the one it answers. Comment text goes in as
//! plain paragraphs (EPUB wants strict XHTML; Hacker News sends loose
//! HTML). Comments still loading are fetched for a second save, as for
//! the PDF book.

use std::path::PathBuf;

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Window};
use hn_api::{Item, ItemId, endpoints};
use html_escape::{encode_double_quoted_attribute as attr, encode_text as text};

use crate::state::{AppState, ItemStore};
use crate::util::format::noun;
use crate::util::{html, time, zip_store};

const CSS: &str = "body{font-family:serif;line-height:1.5}h1{font-family:sans-serif;font-size:1.4em}.meta,.by{font-family:sans-serif;font-size:.8em;color:#77706a}\
.c{border-left:2px solid #ddd;padding-left:.8em;margin:.8em 0}";

/// The book's bytes, how many stories and comments it holds, and what's
/// still to load.
pub struct Epub {
    pub bytes: Vec<u8>,
    pub stories: usize,
    pub comments: usize,
    pub missing: Vec<ItemId>,
}

fn xhtml(title: &str, body: &str) -> Vec<u8> {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" xml:lang=\"en\" lang=\"en\"><head><title>{}</title><link rel=\"stylesheet\" href=\"style.css\"/></head><body>{body}</body></html>\n",
        text(title)
    )
    .into_bytes()
}

/// Hacker News HTML as escaped paragraphs.
fn paragraphs(body: &str) -> String {
    html::plain(body).split("\n\n").filter(|p| !p.trim().is_empty()).map(|p| format!("<p>{}</p>", text(p.trim()))).collect()
}

/// `id` and its replies, nested; counts them and notes what's missing.
fn reply(store: &ItemStore, id: ItemId, out: &mut String, n: &mut usize, missing: &mut Vec<ItemId>) {
    let Some(item) = store.get(id) else { return missing.push(id) };
    if item.is_visible() {
        *n += 1;
        out.push_str(&format!(
            "<div class=\"c\"><p class=\"by\"><b>{}</b> · {}</p>{}",
            text(item.author()),
            time::day(item.time),
            paragraphs(item.text.as_deref().unwrap_or_default())
        ));
    } else {
        out.push_str("<div class=\"c\"><p class=\"by\">(deleted)</p>");
    }
    for kid in &item.kids {
        reply(store, *kid, out, n, missing);
    }
    out.push_str("</div>");
}

fn chapter(store: &ItemStore, root: &Item, missing: &mut Vec<ItemId>) -> (Vec<u8>, usize) {
    let link = root.url.as_deref().map_or(text(root.title()).to_string(), |u| format!("<a href=\"{}\">{}</a>", attr(u), text(root.title())));
    let hn = attr(&endpoints::item_web(root.id)).to_string();
    let mut body = format!("<h1>{link}</h1><p class=\"meta\">by {} · {} · <a href=\"{hn}\">on Hacker News</a></p>", text(root.author()), time::day(root.time));
    body.push_str(&paragraphs(root.text.as_deref().unwrap_or_default()));
    let mut n = 0;
    for kid in &root.kids {
        reply(store, *kid, &mut body, &mut n, missing);
    }
    (xhtml(root.title(), &body), n)
}

/// `ids` in order, under `title`, saved on `day` at `modified` (UTC, `2026-12-11T09:00:00Z`).
pub fn epub(store: &ItemStore, ids: &[ItemId], title: &str, day: &str, modified: &str) -> Epub {
    let (mut files, mut missing, mut toc, mut manifest, mut spine) = (Vec::new(), Vec::new(), String::new(), String::new(), String::new());
    let mut comments = 0;
    for id in ids {
        let Some(root) = store.get(*id).filter(|r| r.is_visible()) else {
            missing.push(*id);
            continue;
        };
        let (page, n) = chapter(store, root, &mut missing);
        comments += n;
        files.push((format!("OEBPS/s{id}.xhtml"), page));
        toc.push_str(&format!("<li><a href=\"s{id}.xhtml\">{}</a> <span class=\"meta\">· {n} {}</span></li>", text(root.title()), noun(n, "comment", "comments")));
        manifest.push_str(&format!("<item id=\"s{id}\" href=\"s{id}.xhtml\" media-type=\"application/xhtml+xml\"/>"));
        spine.push_str(&format!("<itemref idref=\"s{id}\"/>"));
    }
    let stories = files.len();
    let nav =
        format!("<h1>{}</h1><p class=\"meta\">{stories} {} · {day}</p><nav epub:type=\"toc\" id=\"toc\"><ol>{toc}</ol></nav>", text(title), noun(stories, "story", "stories"));
    let key: String = ids.iter().map(ItemId::to_string).collect::<Vec<_>>().join("-");
    let opf = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"id\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:identifier id=\"id\">urn:hackernewt:{:08x}</dc:identifier><dc:title>{}</dc:title><dc:language>en</dc:language><dc:creator>HackerNewt</dc:creator><meta property=\"dcterms:modified\">{modified}</meta></metadata><manifest><item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/><item id=\"css\" href=\"style.css\" media-type=\"text/css\"/>{manifest}</manifest><spine><itemref idref=\"nav\"/>{spine}</spine></package>\n",
        zip_store::crc32(key.as_bytes()),
        text(title)
    );
    let container = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>\n";
    let mut all = vec![
        ("mimetype".to_string(), b"application/epub+zip".to_vec()),
        ("META-INF/container.xml".to_string(), container.as_bytes().to_vec()),
        ("OEBPS/content.opf".to_string(), opf.into_bytes()),
        ("OEBPS/style.css".to_string(), CSS.as_bytes().to_vec()),
        ("OEBPS/nav.xhtml".to_string(), xhtml(title, &nav)),
    ];
    all.extend(files);
    Epub { bytes: zip_store::zip(&all), stories, comments, missing }
}

/// Ask where, then save `ids` as an e-book called `title`.
pub fn save(title: String, ids: Vec<ItemId>, window: &mut Window, cx: &mut App) {
    let one = ids.len() == 1;
    let day = time::day(hn_cache::now());
    let modified = jiff::Timestamp::now().strftime("%Y-%m-%dT%H:%M:%SZ").to_string();
    let Epub { bytes, stories, comments, missing } = epub(AppState::items(cx).read(cx), &ids, &title, &day, &modified);
    let left = missing.len();
    if left > 0 {
        AppState::items(cx).update(cx, |store, cx| store.ensure(missing, cx));
    }
    let home = std::env::home_dir().unwrap_or_default();
    let dir: PathBuf = Some(home.join("Documents")).filter(|d| d.is_dir()).unwrap_or(home);
    let name: String = title.chars().map(|c| if r#"\/:*?"<>|"#.contains(c) { '-' } else { c }).take(80).collect();
    let picked = cx.prompt_for_new_path(&dir, Some(&format!("{}.epub", name.trim())));
    let handle = window.window_handle();
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(path))) = picked.await else { return };
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let what = if one {
            format!("the thread with {comments} {}", noun(comments, "comment", "comments"))
        } else {
            format!("{stories} {}", noun(stories, "story", "stories"))
        };
        let said = match (std::fs::write(&path, bytes), left) {
            (Err(err), _) => format!("Could not write {name}: {err}"),
            (Ok(()), 0) => format!("Saved {what} as an e-book, {name}"),
            (Ok(()), _) => format!("Saved {what} as an e-book, {name}; some comments are still loading, save again in a moment for all of them"),
        };
        let _ = handle.update(cx, |_, window, cx| window.push_notification(said, cx));
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;
    use hn_api::ItemKind;

    #[test]
    fn one_chapter_per_story_in_a_valid_shape() {
        let story = Item { id: 1, kind: ItemKind::Story, title: Some("Tips & tricks".into()), by: Some("ferro".into()), kids: vec![2], ..Item::default() };
        let reply = Item { id: 2, kind: ItemKind::Comment, parent: Some(1), by: Some("ann".into()), text: Some("One<p>Two &lt;b&gt;".into()), ..Item::default() };
        let mut store = ItemStore::default();
        store.insert_for_test([story, reply]);
        let made = epub(&store, &[1, 9], "Read later", "2026-12-11", "2026-12-11T09:00:00Z");
        assert_eq!((made.stories, made.missing.as_slice()), (1, &[9][..]));
        assert!(made.bytes.starts_with(b"PK\x03\x04") && made.bytes[30..].starts_with(b"mimetypeapplication/epub+zip"));
        let raw = String::from_utf8_lossy(&made.bytes);
        assert!(raw.contains("<itemref idref=\"s1\"/>") && raw.contains("<p>Two &lt;b&gt;</p>"));
        assert!(raw.contains("<title>Tips &amp; tricks</title>"));
    }
}

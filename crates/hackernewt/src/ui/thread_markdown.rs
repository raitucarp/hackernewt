//! A whole thread as Markdown, for notes or an archive: the post with its
//! link and counts, then every loaded reply as a nested list, each one
//! credited and linked. Replies that haven't loaded yet are fetched, so a
//! second copy a moment later has them all.

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, ClipboardItem, Window};
use hn_api::{Item, ItemId, endpoints};

use crate::state::{AppState, ItemStore};
use crate::util::{format, html};

/// The Markdown, how many replies it holds, and those still to load.
pub struct Thread {
    pub text: String,
    pub replies: usize,
    pub missing: Vec<ItemId>,
}

/// `text` with each line indented by `pad`, blank lines left empty.
fn indented(text: &str, pad: &str) -> String {
    text.lines().map(|l| if l.trim().is_empty() { String::new() } else { format!("{pad}{l}") }).collect::<Vec<_>>().join("\n")
}

fn head(root: &Item) -> String {
    let web = endpoints::item_web(root.id);
    let mut out = match root.title.as_deref().filter(|t| !t.is_empty()) {
        Some(title) => format!("# {title}\n\n"),
        None => format!("# Comment by {}\n\n", root.author()),
    };
    let points = if root.title.is_some() {
        format!("{} {} · ", root.score, format::noun(root.score.max(0) as usize, "point", "points"))
    } else {
        String::new()
    };
    out += &format!("{points}by {} · [on Hacker News]({web})\n", root.author());
    if let Some(url) = root.url.as_deref() {
        out += &format!("\nLink: <{url}>\n");
    }
    if let Some(text) = root.text.as_deref().filter(|t| !t.is_empty()) {
        out += &format!("\n{}\n", html::plain(text));
    }
    out
}

/// `root` and every loaded reply under it, in reading order.
pub fn thread(store: &ItemStore, root: &Item) -> Thread {
    let mut out = head(root);
    let (mut replies, mut missing) = (0, Vec::new());
    let mut stack: Vec<(ItemId, usize)> = root.kids.iter().rev().map(|id| (*id, 0)).collect();
    if !stack.is_empty() {
        out.push_str("\n## Replies\n\n");
    }
    while let Some((id, depth)) = stack.pop() {
        let Some(item) = store.get(id) else {
            missing.push(id);
            continue;
        };
        let pad = "  ".repeat(depth);
        if item.is_visible() {
            replies += 1;
            out += &format!("{pad}- **{}** · [link]({})\n\n", item.author(), endpoints::item_web(id));
            out += &indented(&html::plain(item.text.as_deref().unwrap_or_default()), &format!("{pad}  "));
            out.push_str("\n\n");
        } else {
            out += &format!("{pad}- *(deleted)*\n\n");
        }
        stack.extend(item.kids.iter().rev().map(|kid| (*kid, depth + 1)));
    }
    Thread { text: out.trim_end().to_string() + "\n", replies, missing }
}

/// Copy `id`'s thread and say how much of it was there.
pub fn copy(id: ItemId, window: &mut Window, cx: &mut App) {
    let store = AppState::items(cx).read(cx);
    let Some(root) = store.get(id).cloned() else { return };
    let Thread { text, replies, missing } = thread(store, &root);
    cx.write_to_clipboard(ClipboardItem::new_string(text));
    let said = match missing.len() {
        0 => format!("Copied the thread with {replies} {}", format::noun(replies, "reply", "replies")),
        n => format!("Copied {replies} {}; {n} more are loading, copy again in a moment for all of them", format::noun(replies, "reply", "replies")),
    };
    if !missing.is_empty() {
        AppState::items(cx).update(cx, |store, cx| store.ensure(missing, cx));
    }
    window.push_notification(said, cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nests_replies_and_counts_gaps() {
        let mut store = ItemStore::default();
        let reply = |id, parent, by: &str, kids: &[ItemId]| Item {
            id,
            parent: Some(parent),
            by: Some(by.into()),
            text: Some(format!("Hi from {by}<p>Second")),
            kids: kids.to_vec(),
            ..Item::default()
        };
        store.insert_for_test([reply(2, 1, "ann", &[3]), reply(3, 2, "bo", &[])]);
        let root = Item { id: 1, by: Some("pg".into()), title: Some("Title".into()), score: 5, kids: vec![2, 9], ..Item::default() };
        let t = thread(&store, &root);
        assert_eq!((t.replies, t.missing), (2, vec![9]));
        assert!(t.text.starts_with("# Title\n\n5 points · by pg · [on Hacker News]("), "{}", t.text);
        assert!(t.text.contains("- **ann** · [link]("), "{}", t.text);
        assert!(t.text.contains("  - **bo** · [link]("), "{}", t.text);
        assert!(t.text.contains("    Hi from bo\n\n    Second"), "{}", t.text);
    }
}

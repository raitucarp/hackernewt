//! A file per tag in the highlights folder, under `Tags/`: every passage
//! with that tag, newest story first, each linking to its story's file
//! (as `[[name]]`, which notes apps such as Obsidian follow) and to Hacker
//! News.

use std::collections::BTreeMap;

use super::super::highlights::Highlight;

/// The folder tag files go in.
pub const DIR: &str = "Tags";

/// `Tags/<tag>.md` for each tag used, with its passages.
pub fn files(list: &[Highlight]) -> Vec<(String, String)> {
    let mut tags: BTreeMap<&str, Vec<&Highlight>> = BTreeMap::new();
    for h in list {
        for tag in &h.tags {
            tags.entry(tag.as_str()).or_default().push(h);
        }
    }
    tags.into_iter()
        .map(|(tag, kept)| {
            let mut text = format!("# #{tag}\n\n{} {}\n", kept.len(), crate::util::format::noun(kept.len(), "passage", "passages"));
            for h in kept {
                let quote: Vec<String> = h.quote.lines().map(|l| format!("> {l}")).collect();
                let story = super::file_name(&h.title);
                let story = story.trim_end_matches(".md");
                text.push_str(&format!("\n{}\n\n— {} in [[{story}]] · [on Hacker News]({})\n", quote.join("\n"), h.by, hn_api::endpoints::item_web(h.item)));
            }
            (format!("{DIR}/{}", super::file_name(tag)), text)
        })
        .collect()
}

/// Whether `name` is a file this folder may delete: a story's, at the top,
/// or a tag's, in `Tags/`.
pub fn ours(name: &str) -> bool {
    match name.split_once('/') {
        None => !name.contains('\\'),
        Some((dir, file)) => dir == DIR && !file.contains(['/', '\\']) && file != ".." && !file.is_empty(),
    }
}

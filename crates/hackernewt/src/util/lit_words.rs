//! Your words, lit inside a post's text: the words you get alerts for and
//! the words you highlight, wrapped in `<mark>` in its Markdown (see
//! `util::markdown`) so the text view tints them. Code, link targets and
//! anything a person typed with `<` in it are left alone.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

/// Marked bodies kept before the cache starts over.
const CAPACITY: usize = 2000;

thread_local! {
    static CACHE: RefCell<HashMap<u64, Option<String>>> = RefCell::new(HashMap::new());
}

/// `markdown` with every whole-word `words` (lowercase) marked in `color`
/// (`#rrggbbaa`), or `None` when none occur or the text can't be marked
/// safely. Memoized.
pub fn mark(markdown: &str, words: &[String], color: &str) -> Option<String> {
    if words.is_empty() {
        return None;
    }
    let mut hasher = DefaultHasher::new();
    (markdown, words, color).hash(&mut hasher);
    let key = hasher.finish();
    if let Some(hit) = CACHE.with_borrow(|c| c.get(&key).cloned()) {
        return hit;
    }
    let marked = compute(markdown, words, color);
    CACHE.with_borrow_mut(|c| {
        if c.len() >= CAPACITY {
            c.clear();
        }
        c.insert(key, marked.clone());
    });
    marked
}

fn compute(markdown: &str, words: &[String], color: &str) -> Option<String> {
    // Raw HTML is off for post text so a typed `<b>` shows as typed; marking
    // turns it on, which is only safe when there is no `<` to begin with.
    if markdown.contains('<') {
        return None;
    }
    let mut out = String::with_capacity(markdown.len() + 64);
    let mut fence: Option<String> = None;
    let mut any = false;
    for (ix, line) in markdown.split('\n').enumerate() {
        if ix > 0 {
            out.push('\n');
        }
        let ticks: String = line.chars().take_while(|c| *c == '`').collect();
        match &fence {
            Some(open) if ticks.len() >= open.len() && line.trim_end() == ticks => fence = None,
            Some(_) => {}
            None if ticks.len() >= 3 => fence = Some(ticks),
            None => {
                any |= mark_line(line, words, color, &mut out);
                continue;
            }
        }
        out.push_str(line);
    }
    any.then_some(out)
}

/// The spans of `line` that may be marked: outside inline code and link
/// destinations.
fn open_spans(line: &str) -> Vec<(usize, usize)> {
    let bytes = line.as_bytes();
    let (mut spans, mut start, mut i) = (Vec::new(), 0, 0);
    while i < bytes.len() {
        let skip_to = if bytes[i] == b'`' {
            let run = bytes[i..].iter().take_while(|b| **b == b'`').count();
            let ticks = &line[i..i + run];
            line[i + run..].find(ticks).map(|end| i + run + end + run)
        } else if bytes[i..].starts_with(b"](") {
            line[i..].find(')').map(|end| i + end + 1).map(|end| end.max(i + 2))
        } else {
            None
        };
        match skip_to {
            Some(end) => {
                let open = if bytes[i] == b']' { i + 1 } else { i };
                spans.push((start, open));
                (start, i) = (end, end);
            }
            None => i += line[i..].chars().next().map_or(1, char::len_utf8),
        }
    }
    spans.push((start, bytes.len()));
    spans
}

fn mark_line(line: &str, words: &[String], color: &str, out: &mut String) -> bool {
    let lower = line.to_ascii_lowercase();
    let mut hits: Vec<(usize, usize)> = Vec::new();
    for (from, to) in open_spans(line) {
        for word in words.iter().filter(|w| !w.is_empty()) {
            let mut at = from;
            while let Some(pos) = lower[at..to].find(word.as_str()) {
                let (s, e) = (at + pos, at + pos + word.len());
                let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
                if edge(line[..s].chars().next_back()) && edge(line[e..].chars().next()) {
                    hits.push((s, e));
                }
                at = e;
            }
        }
    }
    hits.sort_unstable();
    let mut last = 0;
    for (s, e) in hits {
        if s < last || !line.is_char_boundary(s) || !line.is_char_boundary(e) {
            continue;
        }
        out.push_str(&line[last..s]);
        out.push_str(&format!("<mark color=\"{color}\">{}</mark>", &line[s..e]));
        last = e;
    }
    out.push_str(&line[last..]);
    last > 0
}

#[cfg(test)]
mod tests {
    use super::compute;

    const C: &str = "#ffaa0055";

    fn m(text: &str, words: &[&str]) -> Option<String> {
        compute(text, &words.iter().map(|w| w.to_string()).collect::<Vec<_>>(), C)
    }

    #[test]
    fn marks_whole_words_only_ignoring_case() {
        assert_eq!(m("Rust is not trust", &["rust"]).unwrap(), format!("<mark color=\"{C}\">Rust</mark> is not trust"));
        assert_eq!(m("nothing here", &["rust"]), None);
        assert_eq!(m("café — Rust", &["rust"]).unwrap(), format!("café — <mark color=\"{C}\">Rust</mark>"));
    }

    #[test]
    fn leaves_code_links_and_typed_html_alone() {
        assert_eq!(m("`rust` and [rust](https://rust.example)", &["rust"]).unwrap(), format!("`rust` and [<mark color=\"{C}\">rust</mark>](https://rust.example)"));
        assert_eq!(m("```\nrust\n```\nrust", &["rust"]).unwrap(), format!("```\nrust\n```\n<mark color=\"{C}\">rust</mark>"));
        assert_eq!(m("a <b> rust", &["rust"]), None);
    }
}

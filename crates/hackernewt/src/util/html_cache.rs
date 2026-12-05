//! Comment bodies are drawn many times (every repaint, every scroll), but
//! their text never changes. Converting one to Markdown costs several regex
//! passes, so the results are memoized per body.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use gpui_kit::SharedString;

use super::{html, markdown};

/// Bodies kept before the cache starts over (a few MB at most).
const CAPACITY: usize = 6000;

/// A body ready to render.
#[derive(Clone)]
pub struct Prepared {
    /// The body as GitHub-flavoured Markdown.
    pub markdown: SharedString,
    /// Characters of plain text, for "Show more".
    pub chars: usize,
    /// Rough height, for masonry balancing.
    pub weight: usize,
}

thread_local! {
    static CACHE: RefCell<HashMap<u64, Prepared>> = RefCell::new(HashMap::new());
}

fn key(raw: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    raw.hash(&mut hasher);
    hasher.finish()
}

pub fn prepared(raw: &str) -> Prepared {
    let key = key(raw);
    if let Some(hit) = CACHE.with_borrow(|cache| cache.get(&key).cloned()) {
        return hit;
    }
    let plain = html::plain(raw).chars().count();
    let fresh = Prepared { markdown: markdown::from_hn(raw).into(), chars: plain, weight: plain / 60 + raw.matches("<p>").count() + 3 };
    CACHE.with_borrow_mut(|cache| {
        if cache.len() >= CAPACITY {
            cache.clear();
        }
        cache.insert(key, fresh.clone());
    });
    fresh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_uncached_helpers() {
        let raw = "a &amp; b<p><i>c</i>";
        let first = prepared(raw);
        assert_eq!(first.markdown.as_ref(), markdown::from_hn(raw));
        // Plain text "a & b", blank line, "c": 8 chars and one paragraph break.
        assert_eq!(first.weight, 4);
        assert_eq!(prepared(raw).chars, first.chars);
    }
}

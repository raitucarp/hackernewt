//! Text with every occurrence of some words drawn bold in the accent
//! colour, ignoring ASCII case: search results and find in a thread.

use std::ops::Range;

use gpui_kit::{HighlightStyle, SharedString, StyledText};

use crate::theme::Palette;

/// Where `needles` (lowercase) occur in `text`, sorted, overlaps merged.
pub fn ranges(text: &str, needles: &[String]) -> Vec<Range<usize>> {
    let lower = text.to_ascii_lowercase();
    let mut ranges: Vec<Range<usize>> = Vec::new();
    for needle in needles.iter().filter(|n| !n.is_empty()) {
        let mut from = 0;
        while let Some(pos) = lower[from..].find(needle.as_str()) {
            let start = from + pos;
            ranges.push(start..start + needle.len());
            from = start + needle.len();
        }
    }
    ranges.sort_by_key(|r| r.start);
    let mut merged: Vec<Range<usize>> = Vec::with_capacity(ranges.len());
    for r in ranges {
        match merged.last_mut() {
            Some(last) if r.start <= last.end => last.end = last.end.max(r.end),
            _ => merged.push(r),
        }
    }
    merged.retain(|r| text.is_char_boundary(r.start) && text.is_char_boundary(r.end));
    merged
}

/// `text` with `needles` (lowercase) marked.
pub fn marked(text: &str, needles: &[String], p: &Palette) -> StyledText {
    let style = HighlightStyle { color: Some(p.ember), font_weight: Some(gpui_kit::FontWeight::BOLD), ..Default::default() };
    StyledText::new(SharedString::from(text.to_string())).with_highlights(ranges(text, needles).into_iter().map(|r| (r, style)))
}

/// The words of a search query worth marking: lowercase, two letters or more.
pub fn words(query: &str) -> Vec<String> {
    query.split_whitespace().map(str::to_ascii_lowercase).filter(|w| w.len() > 1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_occurrence_ignoring_case() {
        assert_eq!(ranges("Rust and rust, RUST", &["rust".into()]), vec![0..4, 9..13, 15..19]);
        assert_eq!(ranges("cargo", &["rust".into()]), Vec::<Range<usize>>::new());
    }

    #[test]
    fn overlapping_words_merge() {
        assert_eq!(ranges("rustacean", &words("rust rustacean")), vec![0..9]);
    }
}

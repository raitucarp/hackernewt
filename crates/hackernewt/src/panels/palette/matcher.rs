//! Fuzzy matching for the command palette. Every word typed must appear
//! in the text, in full or as letters in order ("stg" finds "Settings").
//! Whole words beat scattered letters, and earlier matches beat later ones.

/// Like [`score`], but every word must appear whole. For long text, where
/// scattered letters would match almost anything.
pub fn words(query: &str, text: &str) -> Option<i32> {
    let text = text.to_lowercase();
    query.split_whitespace().map(|w| w.to_lowercase()).try_fold(0, |total, w| text.contains(&w).then(|| total + word_score(&w, &text).unwrap_or(0)))
}

/// How well `query` matches `text`; `None` when it doesn't. Higher is better.
pub fn score(query: &str, text: &str) -> Option<i32> {
    let text = text.to_lowercase();
    let mut total = 0;
    for word in query.split_whitespace() {
        total += word_score(&word.to_lowercase(), &text)?;
    }
    Some(total)
}

fn boundary(text: &[char], at: usize) -> bool {
    at == 0 || !text[at - 1].is_alphanumeric()
}

fn word_score(word: &str, text: &str) -> Option<i32> {
    let chars: Vec<char> = text.chars().collect();
    let needle: Vec<char> = word.chars().collect();
    if needle.is_empty() {
        return Some(0);
    }
    // A whole substring: best at the start of a word, then the earlier the better.
    if let Some(byte) = text.find(word) {
        let at = text[..byte].chars().count();
        let start = if boundary(&chars, at) { 40 } else { 0 };
        return Some(100 + start + 4 * needle.len() as i32 - at.min(40) as i32);
    }
    // Letters in order, rewarding word starts and runs.
    let (mut score, mut from, mut last) = (0, 0, None::<usize>);
    for c in &needle {
        let at = (from..chars.len()).find(|&i| chars[i] == *c)?;
        score += 2;
        if boundary(&chars, at) {
            score += 8;
        }
        if last.is_some_and(|l| l + 1 == at) {
            score += 5;
        }
        score -= (at - from).min(6) as i32;
        last = Some(at);
        from = at + 1;
    }
    Some(score)
}

#[cfg(test)]
mod tests {
    use super::{score, words};

    #[test]
    fn words_and_letters_match() {
        assert!(score("set", "Settings").is_some());
        assert!(score("stg", "Settings").is_some());
        assert!(score("new stor", "New stories").is_some());
        assert!(score("xyz", "Settings").is_none());
        assert!(score("stor new", "New stories").is_some());
        assert_eq!(score("", "anything"), Some(0));
        assert!(words("notes app", "A local-first notes app").is_some());
        assert!(words("nts", "A local-first notes app").is_none());
    }

    #[test]
    fn better_matches_rank_higher() {
        // A word start beats the middle of a word.
        assert!(score("show", "Show HN") > score("show", "Slideshow"));
        // A substring beats scattered letters.
        assert!(score("dark", "Dark theme") > score("dark", "Data & sync, account"));
        // Word starts beat letters lost inside words.
        assert!(score("sh", "Show HN") > score("sh", "Fresh"));
    }
}

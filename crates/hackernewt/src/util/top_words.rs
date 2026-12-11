//! The words a thread keeps coming back to: each word of four letters or
//! more, counted once per comment that uses it, leaving out everyday words
//! ("because", "really", "think") so what's left is what people talked
//! about. For At a glance (see `ui::thread_glance`).

use std::collections::{HashMap, HashSet};

/// Everyday words that say nothing about a thread.
const COMMON: &str = "\
    about actually after again against also always another anyone anything around because been before being best better both came can't come could \
    couldn't didn't does doesn't doing done don't down each else enough even ever every fact feel find first from getting give going gone good great have \
    having here home http https into isn't it's just keep kind know last less like little long look lot made make makes many maybe mean might more most \
    much must need never next nice nothing once only other others over part people point pretty probably quite rather really right said same seem seems \
    should since some someone something still such sure take than that that's their them then there there's these they they're thing things think this \
    those though through time today together took true until used using very want wants wasn't well went were what what's when where whether which \
    while will with without won't work would wouldn't yeah year years small large bigger smaller you're your you've i've i'm i'd we're www. com";

fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '-'))
        .map(|w| w.trim_matches(|c| c == '\'' || c == '-').to_lowercase())
        .filter(|w| w.chars().count() >= 4 && !w.chars().all(|c| c.is_ascii_digit()))
}

/// The `n` words used in the most `texts` (plain text), with how many used
/// each; ties go to the word heard first. Words used once are left out.
pub fn top<'a>(texts: impl IntoIterator<Item = &'a str>, n: usize) -> Vec<(String, usize)> {
    let common: HashSet<&str> = COMMON.split_whitespace().collect();
    let mut count: HashMap<String, (usize, usize)> = HashMap::new();
    for text in texts {
        let mut seen = HashSet::new();
        for word in words(text).filter(|w| !common.contains(w.as_str())) {
            if seen.insert(word.clone()) {
                let order = count.len();
                count.entry(word).or_insert((0, order)).0 += 1;
            }
        }
    }
    let mut found: Vec<(String, (usize, usize))> = count.into_iter().filter(|(_, (n, _))| *n > 1).collect();
    found.sort_by_key(|(_, (n, order))| (std::cmp::Reverse(*n), *order));
    found.into_iter().take(n).map(|(w, (n, _))| (w, n)).collect()
}

#[cfg(test)]
mod tests {
    use super::top;

    #[test]
    fn counts_words_once_per_comment_without_everyday_ones() {
        let texts = ["Plain files beat a sync service, really.", "Files files files: Markdown files.", "I think Markdown is fine for files", "Sync conflicts happen in 2024"];
        assert_eq!(top(texts, 3), [("files".to_string(), 3), ("sync".to_string(), 2), ("markdown".to_string(), 2)]);
    }
}

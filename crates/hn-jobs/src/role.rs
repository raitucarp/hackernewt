//! The hiring clause: verb, role phrase, location, tagline.

use std::sync::LazyLock;

use regex::Regex;

use crate::classify::{has_role_word, strip_work_mode};
use crate::text::{title_case, trim_separators};

static VERB: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:(?:is|are|we're|we are|now)\s+)*(?:actively\s+)?(?:hiring|looking\s+for|seeking|seeks|recruiting|wants|needs)\b\s*:?\s*").unwrap());
static ARTICLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(?:(?:a|an|the|our|its|their|several|multiple|two|three)\s+)+").unwrap());
static BOUNDARY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\s+(to|who|that|which|for|with|in|at|from|building|working|so|because)\s+|\s+[–—-]\s+|[;:|(\[]|\s/\s").unwrap());
static COORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\s+(?:and|&|or)\s+|\s*/\s*|,\s*").unwrap());
static CONNECTOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(?:to|who|that|which|and|so|because)\s+").unwrap());
static PLACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^((?:[A-Z][\w.]*|NYC|SF)(?:(?:\s+|,\s*)(?:[A-Z][\w.]*))*)").unwrap());

/// Everything after the company and cohort.
#[derive(Debug, Default, PartialEq)]
pub struct Clause {
    pub roles: Vec<String>,
    pub location: Option<String>,
    pub tagline: Option<String>,
    pub company: Option<String>,
}

pub fn parse_clause(rest: &str) -> Clause {
    let rest = trim_separators(rest);
    let after_verb = VERB.replace(rest, "");
    let had_verb = after_verb.len() != rest.len();
    let body = after_verb.trim();
    // "Is Hiring – Help us build…" has no role; "Is Hiring – ML Engineer" does.
    let body = if body.starts_with(['–', '—', '-', ':', '|']) {
        let after = trim_separators(body);
        if !has_role_word(after) || after.split_whitespace().count() > 8 {
            return Clause { tagline: tagline(after), ..Default::default() };
        }
        after
    } else {
        body
    };
    if body.is_empty() {
        return Clause::default();
    }
    let body = ARTICLE.replace(body, "").into_owned();
    let (phrase, tail, word) = match BOUNDARY.captures(&body) {
        Some(c) => {
            let m = c.get(0).unwrap();
            let word = c.get(1).map(|w| w.as_str().to_ascii_lowercase()).unwrap_or_else(|| m.as_str().trim().to_string());
            (body[..m.start()].to_string(), body[m.end()..].to_string(), word)
        }
        None => (body.clone(), String::new(), String::new()),
    };
    let (phrase, tail, word) = shared_noun_list(phrase, tail, word);
    if !had_verb && !has_role_word(&phrase) {
        return Clause { tagline: tagline(&body), ..Default::default() };
    }
    let mut clause = Clause { roles: split_roles(&phrase), ..Default::default() };
    let tail = match word.as_str() {
        "in" => take_place(&tail, &mut clause.location),
        "at" => take_place(&tail, &mut clause.company),
        "(" | "[" => parenthetical(&tail, &mut clause.location),
        "to" | "who" | "that" | "which" | "for" | "with" | "building" | "working" => {
            format!("{word} {tail}")
        }
        _ => tail,
    };
    clause.tagline = tagline(&tail);
    clause
}

/// `ML, AI, product, & design engineers` shares one noun: keep the list.
/// Otherwise a comma ends the role (`Senior Engineer, Remote`).
fn shared_noun_list(phrase: String, tail: String, word: String) -> (String, String, String) {
    let Some((head, rest)) = phrase.split_once(',') else { return (phrase, tail, word) };
    let last = phrase.rsplit([',', '&']).next().unwrap_or_default();
    if has_role_word(last) && phrase.split_whitespace().count() <= 10 {
        return (phrase, tail, word);
    }
    let tail = format!("{rest} {word} {tail}");
    (head.to_string(), tail, ",".to_string())
}

fn split_roles(phrase: &str) -> Vec<String> {
    let phrase = strip_work_mode(phrase);
    let parts: Vec<&str> = COORD.split(&phrase).map(str::trim).filter(|p| !p.is_empty()).collect();
    let all_roles = parts.len() > 1 && parts.iter().all(|p| has_role_word(p));
    let parts = if all_roles { parts } else { vec![phrase.trim()] };
    parts.into_iter().filter(|p| !p.is_empty() && p.split_whitespace().count() <= 8).map(title_case).collect()
}

fn take_place(tail: &str, slot: &mut Option<String>) -> String {
    match PLACE.find(tail) {
        Some(m) => {
            *slot = Some(m.as_str().trim_end_matches(',').to_string());
            tail[m.end()..].to_string()
        }
        None => tail.to_string(),
    }
}

/// `(Remote, US/Canada)` → location `US/Canada`, rest of title after `)`.
fn parenthetical(tail: &str, slot: &mut Option<String>) -> String {
    let (inside, after) = tail.split_once([')', ']']).unwrap_or((tail, ""));
    let place = strip_work_mode(inside);
    let place = trim_separators(&place);
    if !place.is_empty() && place.split_whitespace().count() <= 5 {
        *slot = Some(place.to_string());
    }
    after.to_string()
}

fn tagline(tail: &str) -> Option<String> {
    let t = trim_separators(tail);
    let t = CONNECTOR.replace(t, "");
    let t = trim_separators(&t);
    let mut chars = t.chars();
    let first = chars.next()?;
    Some(first.to_uppercase().chain(chars).collect())
}

//! Locating the company in titles that carry no YC cohort.

use std::sync::LazyLock;

use regex::Regex;

use crate::classify::has_role_word;
use crate::text::trim_separators;

static VERB_ANYWHERE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:is|are)\s+(?:now\s+)?(?:hiring|looking\s+for|seeking)\b|\bhiring\b|\bseeks\b").unwrap());

const SEPARATORS: [&str; 5] = [" – ", " — ", " - ", ": ", " | "];

/// Split a title without a cohort into `(company, rest)`.
///
/// * `Gumroad is hiring a Head of Design` → company before the verb.
/// * `Acme – Senior Engineer` → company first.
/// * `Head of Software Engineering – NOX Metals` → role first, company last;
///   the rest is rewritten as `hiring <role>` so the clause parser sees it.
pub fn split_company(raw: &str) -> (Option<String>, String) {
    if let Some(m) = VERB_ANYWHERE.find(raw) {
        let company = trim_separators(&raw[..m.start()]);
        let company = (!company.is_empty() && company.split_whitespace().count() <= 6).then(|| company.to_string());
        return (company, raw[m.start()..].to_string());
    }
    for sep in SEPARATORS {
        let Some((left, right)) = raw.split_once(sep) else { continue };
        let (left, right) = (left.trim(), right.trim());
        if has_role_word(left) && !has_role_word(right) {
            return (Some(right.to_string()), format!("hiring {left}"));
        }
        return (Some(left.to_string()), right.to_string());
    }
    (None, raw.to_string())
}

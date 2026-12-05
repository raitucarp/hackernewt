//! Small string helpers shared by the parser stages.

/// Words kept lower-case inside a title-cased role.
const SMALL_WORDS: &[&str] = &["of", "and", "for", "the", "a", "an", "in", "on", "at", "to", "&"];
/// Tokens with fixed spelling.
const FIXED: &[&str] = &[
    "AI", "ML", "UX", "UI", "QA", "SRE", "iOS", "API", "APIs", "CTO", "CEO", "COO", "CFO", "VP", "SWE", "GTM", "DevOps", "LLM", "LLMs", "B2B", "SaaS", "AR", "VR", "GPU", "HPC",
    "IC",
];

/// Decode entities and collapse whitespace.
pub fn normalize(title: &str) -> String {
    let decoded = html_escape::decode_html_entities(title);
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Trim spaces and separator punctuation at both ends.
pub fn trim_separators(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || "-–—:|,;.•/".contains(c))
}

/// Split `"left at right"` on the last standalone `word`.
pub fn rsplit_word<'a>(s: &'a str, word: &str) -> Option<(&'a str, &'a str)> {
    let needle = format!(" {word} ");
    let lower = s.to_ascii_lowercase();
    let ix = lower.rfind(&needle)?;
    let (left, right) = (s[..ix].trim(), s[ix + needle.len()..].trim());
    (!left.is_empty() && !right.is_empty()).then_some((left, right))
}

/// Title-case a role while respecting acronyms and small words.
pub fn title_case(s: &str) -> String {
    s.split_whitespace().enumerate().map(|(ix, word)| fix_word(ix, word)).collect::<Vec<_>>().join(" ")
}

fn fix_word(ix: usize, word: &str) -> String {
    if let Some(fixed) = FIXED.iter().find(|f| f.eq_ignore_ascii_case(word)) {
        return fixed.to_string();
    }
    if ix > 0 && SMALL_WORDS.contains(&word.to_ascii_lowercase().as_str()) {
        return word.to_ascii_lowercase();
    }
    // Keep words that already carry inner capitals ("GraphQL", "PhD").
    if word.chars().skip(1).any(|c| c.is_uppercase()) {
        return word.to_string();
    }
    word.split('-')
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect::<String>(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_cases_roles() {
        assert_eq!(title_case("senior ML engineer"), "Senior ML Engineer");
        assert_eq!(title_case("head of design"), "Head of Design");
        assert_eq!(title_case("full-stack ios developer"), "Full-Stack iOS Developer");
    }
}

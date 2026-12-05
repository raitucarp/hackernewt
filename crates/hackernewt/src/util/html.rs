//! Hacker News bodies are a small HTML subset (`<p>`, `<i>`, `<a>`,
//! `<pre><code>`). These helpers derive plain text from it for previews,
//! search snippets and length estimates (`markdown` prepares it for display).

use std::sync::LazyLock;

use regex::Regex;

static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<[^>]*>").unwrap());
static PARA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<p>").unwrap());

/// Text without tags and entities, paragraphs separated by blank lines.
pub fn plain(html: &str) -> String {
    let spaced = PARA.replace_all(html, "\n\n");
    let stripped = TAG.replace_all(&spaced, "");
    html_escape::decode_html_entities(&stripped).trim().to_string()
}

/// First `max` characters of [`plain`], cut at a word boundary.
pub fn excerpt(html: &str, max: usize) -> String {
    let text = plain(html).replace('\n', " ");
    if text.chars().count() <= max {
        return text;
    }
    let cut: String = text.chars().take(max).collect();
    let cut = cut.rsplit_once(' ').map(|(head, _)| head).unwrap_or(&cut);
    format!("{cut}…")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hn_paragraphs() {
        assert_eq!(plain("a &amp; b<p><i>c</i>"), "a & b\n\nc");
        assert_eq!(excerpt("one two three four", 9), "one two…");
    }
}

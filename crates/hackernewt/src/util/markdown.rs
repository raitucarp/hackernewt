//! Hacker News bodies arrive as a small HTML subset (`<p>`, `<i>`, `<a>`,
//! `<pre><code>`), but people type Markdown habits into them: `> quotes`,
//! `- lists`, `` `code` ``, `**bold**`, `~~strike~~`. [`from_hn`] turns a
//! body into GitHub-flavoured Markdown so all of that renders, and HN's own
//! markup keeps its meaning (italics, links, code blocks).

use std::sync::LazyLock;

use regex::{Captures, Regex};

static PRE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<pre>\s*<code>(.*?)</code>\s*</pre>").unwrap());
static LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)<a\s[^>]*?href="([^"]*)"[^>]*>(.*?)</a>"#).unwrap());
static ITALIC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<i>\s*(.*?)\s*</i>").unwrap());
static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<[^>]*>").unwrap());
static PARA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<p>").unwrap());

fn decode(text: &str) -> String {
    html_escape::decode_html_entities(text).into_owned()
}

/// A URL safe as a Markdown link destination (and from the tag stripper).
fn destination(url: &str) -> String {
    decode(url).replace(' ', "%20").replace('(', "%28").replace(')', "%29").replace('<', "%3C").replace('>', "%3E")
}

/// One paragraph's inline markup, as Markdown.
fn inline(html: &str) -> String {
    let html = html.replace(['\n', '\r'], " ");
    let linked = LINK.replace_all(&html, |c: &Captures| {
        let label = TAG.replace_all(&c[2], "").replace('[', r"\[").replace(']', r"\]");
        format!("[{}]({})", label.trim(), destination(&c[1]))
    });
    let italic = ITALIC.replace_all(&linked, |c: &Captures| if c[1].is_empty() { String::new() } else { format!("*{}*", &c[1]) });
    decode(&TAG.replace_all(&italic, "")).trim().to_string()
}

/// Keep a paragraph from turning into a block HN never meant: a heading
/// ("# of users") or an indented code block.
fn block(line: String) -> String {
    let line = line.trim_start().to_string();
    if line.starts_with('#') { format!(r"\{line}") } else { line }
}

/// A fenced code block, without HN's two-space indent and longer than any
/// backtick run inside.
fn fence(html: &str) -> String {
    let code = decode(&TAG.replace_all(html, ""));
    let lines: Vec<&str> = code.trim_end().lines().collect();
    let indent = lines.iter().filter(|l| !l.trim().is_empty()).map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
    let body: Vec<&str> = lines.iter().map(|l| l.get(indent..).unwrap_or("")).collect();
    let longest = code.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let ticks = "`".repeat(longest.max(2) + 1);
    format!("{ticks}\n{}\n{ticks}", body.join("\n").trim_matches('\n'))
}

fn prose(html: &str, out: &mut Vec<String>) {
    for para in PARA.split(html) {
        let line = inline(para);
        if !line.is_empty() {
            out.push(block(line));
        }
    }
}

/// An HN body as GitHub-flavoured Markdown, paragraphs separated by blank lines.
pub fn from_hn(html: &str) -> String {
    let mut out = Vec::new();
    let mut last = 0;
    for cap in PRE.captures_iter(html) {
        let whole = cap.get(0).expect("match");
        prose(&html[last..whole.start()], &mut out);
        out.push(fence(&cap[1]));
        last = whole.end();
    }
    prose(&html[last..], &mut out);
    out.join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_become_blockquotes() {
        assert_eq!(from_hn("a<p>&gt; Who sent you?<p>b"), "a\n\n> Who sent you?\n\nb");
    }

    #[test]
    fn italics_links_and_entities() {
        assert_eq!(from_hn("I wasn&#x27;t <i>sent</i> by a &lt;b&gt; &amp; c"), "I wasn't *sent* by a <b> & c");
        let link = r#"see <a href="https:&#x2F;&#x2F;e.com&#x2F;a_b?x=1&amp;y=2" rel="nofollow">https:&#x2F;&#x2F;e.com&#x2F;a_b</a>"#;
        assert_eq!(from_hn(link), "see [https://e.com/a_b](https://e.com/a_b?x=1&y=2)");
    }

    #[test]
    fn code_blocks_are_fenced_and_dedented() {
        let html = "x<p><pre><code>  let a = &lt;T&gt;;\n    b\n</code></pre>after";
        assert_eq!(from_hn(html), "x\n\n```\nlet a = <T>;\n  b\n```\n\nafter");
    }

    #[test]
    fn stray_headings_stay_text() {
        assert_eq!(from_hn("# of users<p>- one<p>- two"), "\\# of users\n\n- one\n\n- two");
    }
}

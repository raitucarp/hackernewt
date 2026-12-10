//! Hacker News's comment formatting, as it will look once posted: blank
//! lines split paragraphs, text between asterisks is italic, lines
//! indented by two or more spaces are code, and web addresses become
//! links. Everything else is plain text (HTML is escaped). Used for the
//! preview under the reply box.

/// `text` as typed, in the HTML Hacker News would make of it.
pub fn to_html(text: &str) -> String {
    let mut out = String::new();
    let mut code: Vec<&str> = Vec::new();
    let mut para: Vec<&str> = Vec::new();
    let flush_para = |para: &mut Vec<&str>, out: &mut String| {
        if !para.is_empty() {
            if !out.is_empty() {
                out.push_str("<p>");
            }
            out.push_str(&inline(&para.join(" ")));
            para.clear();
        }
    };
    let flush_code = |code: &mut Vec<&str>, out: &mut String| {
        if !code.is_empty() {
            out.push_str("<p><pre><code>");
            out.push_str(&escape(&code.join("\n")));
            out.push_str("</code></pre>");
            code.clear();
        }
    };
    for line in text.lines() {
        if line.starts_with("  ") && !line.trim().is_empty() {
            flush_para(&mut para, &mut out);
            code.push(line);
        } else if line.trim().is_empty() {
            flush_para(&mut para, &mut out);
            flush_code(&mut code, &mut out);
        } else {
            flush_code(&mut code, &mut out);
            para.push(line.trim());
        }
    }
    flush_para(&mut para, &mut out);
    flush_code(&mut code, &mut out);
    out
}

/// Whether `text` uses anything beyond plain paragraphs.
pub fn formatted(text: &str) -> bool {
    let html = to_html(text);
    ["<i>", "<pre>", "<a "].iter().any(|tag| html.contains(tag))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// One paragraph: links, then italics between asterisks (a `\*` stays an
/// asterisk), the rest escaped.
fn inline(text: &str) -> String {
    let mut out = String::new();
    for (i, word) in text.split(' ').enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let trimmed = word.trim_end_matches(['.', ',', ')', '!', '?', ';', ':']);
        if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            let url = escape(trimmed);
            out.push_str(&format!("<a href=\"{url}\" rel=\"nofollow\">{url}</a>{}", escape(&word[trimmed.len()..])));
        } else {
            out.push_str(&escape(word));
        }
    }
    italics(&out)
}

/// `*a*` → `<i>a</i>` when the asterisks hug text; `\*` → `*`.
fn italics(text: &str) -> String {
    let marks: Vec<usize> = text.match_indices('*').map(|(i, _)| i).filter(|&i| i == 0 || &text[i - 1..i] != "\\").collect();
    let mut out = String::new();
    let mut last = 0;
    for &[open, close] in marks.as_chunks::<2>().0 {
        let inner = &text[open + 1..close];
        if inner.is_empty() || inner.starts_with(' ') || inner.ends_with(' ') {
            continue;
        }
        out.push_str(&text[last..open]);
        out.push_str(&format!("<i>{inner}</i>"));
        last = close + 1;
    }
    out.push_str(&text[last..]);
    out.replace("\\*", "*")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paragraphs_italics_code_and_links() {
        assert_eq!(to_html("one\ntwo\n\nthree"), "one two<p>three");
        assert_eq!(to_html("I *really* mean it"), "I <i>really</i> mean it");
        assert_eq!(to_html("2 * 3 * 4 and \\*not\\*"), "2 * 3 * 4 and *not*");
        assert_eq!(to_html("Try:\n\n  fn main() {}\n  // <ok>\n\nDone"), "Try:<p><pre><code>  fn main() {}\n  // &lt;ok&gt;</code></pre><p>Done");
        assert_eq!(to_html("See https://example.com/a."), "See <a href=\"https://example.com/a\" rel=\"nofollow\">https://example.com/a</a>.");
        assert!(formatted("a *b*") && formatted("  code") && !formatted("just text\n\nmore"));
    }
}

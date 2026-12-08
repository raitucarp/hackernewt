//! Reading a tag: where it ends, where a raw-text element closes, and
//! the few attributes reading mode cares about.

/// What reading mode keeps of a tag's attributes.
#[derive(Default)]
pub struct Attrs {
    pub hints: String,
    pub class: String,
    pub hidden: bool,
    pub open: bool,
}

pub fn attributes(attrs: &str) -> Attrs {
    let mut out = Attrs::default();
    let (mut hints, mut hidden) = (String::new(), false);
    let mut rest = attrs;
    while let Some(start) = rest.find(|c: char| !c.is_whitespace() && c != '/') {
        rest = &rest[start..];
        let name_end = rest.find(|c: char| c.is_whitespace() || c == '=').unwrap_or(rest.len());
        let name = rest[..name_end].to_ascii_lowercase();
        rest = rest[name_end..].trim_start();
        let mut value = "";
        if let Some(after) = rest.strip_prefix('=') {
            let after = after.trim_start();
            let (v, next) = match after.chars().next() {
                Some(q @ ('"' | '\'')) => after[1..].find(q).map_or((&after[1..], ""), |end| (&after[1..1 + end], &after[end + 2..])),
                _ => after.find(char::is_whitespace).map_or((after, ""), |end| (&after[..end], &after[end..])),
            };
            (value, rest) = (v, next);
        }
        match name.as_str() {
            "class" | "id" | "role" | "itemprop" => {
                if name == "class" {
                    out.class = value.to_ascii_lowercase();
                }
                hints.push(' ');
                hints.push_str(&value.to_ascii_lowercase());
            }
            "hidden" => hidden = true,
            "open" => out.open = true,
            "aria-hidden" => hidden |= value.eq_ignore_ascii_case("true"),
            "style" => {
                let style: String = value.to_ascii_lowercase().split_whitespace().collect();
                hidden |= style.contains("display:none") || style.contains("visibility:hidden");
            }
            _ => {}
        }
    }
    Attrs { hints: hints.trim().to_string(), hidden, ..out }
}

/// Where `</name` next appears in `html`, ignoring case.
pub fn find_close(html: &str, name: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(at) = html[from..].find("</") {
        let start = from + at;
        let end = start + 2 + name.len();
        if html.get(start + 2..end).is_some_and(|n| n.eq_ignore_ascii_case(name)) {
            return Some(start);
        }
        from = start + 2;
    }
    None
}

/// The end of the tag starting at `html[0] == '<'`, past quoted `>`s.
pub fn tag_end(html: &str) -> usize {
    let mut quote = None;
    for (i, c) in html.char_indices().skip(1) {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '>') => return i + 1,
            _ => {}
        }
    }
    html.len()
}

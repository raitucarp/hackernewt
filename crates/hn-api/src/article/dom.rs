//! A forgiving HTML tree for reading mode. Real pages leave `<li>` and
//! `<p>` open, nest blocks inside paragraphs and hide text in scripts; this
//! closes what the HTML rules imply, drops raw-text elements and keeps
//! only what reading mode needs: tags, text and a few attributes.

use html_escape::decode_html_entities;

use super::tags::{attributes, find_close, tag_end};

#[derive(Debug, Default)]
pub struct Node {
    /// Lowercase element name; empty for text.
    pub tag: String,
    /// Decoded text, for text nodes.
    pub text: String,
    /// The class, id, role and itemprop, lowercased: what the element holds.
    pub hints: String,
    /// The class alone, to tell repeated containers apart from others.
    pub class: String,
    /// Hidden by an attribute or inline style, or a closed `<details>`.
    pub hidden: bool,
    pub parent: usize,
    pub children: Vec<usize>,
}

/// Nodes in document order; 0 is the root, and parents come before children.
pub struct Dom {
    pub nodes: Vec<Node>,
}

const VOID: &[&str] = &["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr"];
/// Elements whose content is raw text, never markup; reading mode drops it.
const RAW: &[&str] = &["script", "style", "textarea", "title", "noscript", "iframe", "xmp", "noembed", "noframes"];
/// Opening one of these closes an open `<p>`.
const CLOSES_P: &[&str] = &[
    "address",
    "article",
    "aside",
    "blockquote",
    "dd",
    "details",
    "dialog",
    "div",
    "dl",
    "dt",
    "fieldset",
    "figcaption",
    "figure",
    "footer",
    "form",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hgroup",
    "hr",
    "li",
    "main",
    "menu",
    "nav",
    "ol",
    "p",
    "pre",
    "section",
    "table",
    "ul",
];
const HEADINGS: &[&str] = &["h1", "h2", "h3", "h4", "h5", "h6"];

/// What opening `tag` closes, and the elements that stop the search.
fn implied(tag: &str) -> Option<(&'static [&'static str], &'static [&'static str])> {
    Some(match tag {
        "li" => (&["li"], &["ul", "ol", "menu"]),
        "dt" | "dd" => (&["dt", "dd"], &["dl"]),
        "tr" => (&["tr", "td", "th"], &["table", "tbody", "thead", "tfoot"]),
        "td" | "th" => (&["td", "th"], &["tr", "table"]),
        "option" => (&["option"], &["select", "datalist"]),
        _ => return None,
    })
}

struct Builder {
    nodes: Vec<Node>,
    stack: Vec<usize>,
}

impl Builder {
    fn top(&self) -> usize {
        *self.stack.last().unwrap_or(&0)
    }

    fn push(&mut self, node: Node) -> usize {
        let id = self.nodes.len();
        let parent = self.top();
        self.nodes[parent].children.push(id);
        self.nodes.push(Node { parent, ..node });
        id
    }

    fn text(&mut self, raw: &str) {
        if raw.is_empty() {
            return;
        }
        let text = decode_html_entities(raw);
        let parent = self.top();
        if let Some(&last) = self.nodes[parent].children.last()
            && self.nodes[last].tag.is_empty()
        {
            self.nodes[last].text.push_str(&text);
            return;
        }
        self.push(Node { text: text.into_owned(), ..Node::default() });
    }

    /// Pop back to the nearest open element in `names`, unless one of
    /// `stops` comes first.
    fn close_open(&mut self, names: &[&str], stops: &[&str]) {
        for at in (1..self.stack.len()).rev() {
            let tag = self.nodes[self.stack[at]].tag.as_str();
            if names.contains(&tag) {
                self.stack.truncate(at);
                return;
            }
            if stops.contains(&tag) {
                return;
            }
        }
    }

    fn open(&mut self, tag: String, attrs: &str) {
        if CLOSES_P.contains(&tag.as_str()) {
            self.close_open(&["p"], &["td", "th", "table", "button", "template"]);
        }
        if let Some((names, stops)) = implied(&tag) {
            self.close_open(names, stops);
        }
        if HEADINGS.contains(&tag.as_str()) && HEADINGS.contains(&self.nodes[self.top()].tag.as_str()) {
            self.stack.pop();
        }
        let attrs = attributes(attrs);
        let hidden = attrs.hidden || (tag == "details" && !attrs.open);
        let void = VOID.contains(&tag.as_str());
        let id = self.push(Node { tag, hints: attrs.hints, class: attrs.class, hidden, ..Node::default() });
        if !void {
            self.stack.push(id);
        }
    }
}

pub fn parse(html: &str) -> Dom {
    let mut b = Builder { nodes: vec![Node { tag: "#root".into(), ..Node::default() }], stack: vec![0] };
    let mut i = 0;
    while i < html.len() {
        let Some(lt) = html[i..].find('<') else {
            b.text(&html[i..]);
            break;
        };
        b.text(&html[i..i + lt]);
        i += lt;
        let rest = &html[i..];
        let next = rest[1..].chars().next().unwrap_or(' ');
        if rest.starts_with("<!--") {
            i += rest.find("-->").map_or(rest.len(), |end| end + 3);
        } else if next == '!' || next == '?' {
            i += rest.find('>').map_or(rest.len(), |end| end + 1);
        } else if next == '/' {
            let end = rest.find('>').map_or(rest.len(), |end| end + 1);
            let name = rest[2..end].trim_end_matches('>').trim().to_ascii_lowercase();
            if let Some(at) = b.stack.iter().rposition(|&id| b.nodes[id].tag == name).filter(|&at| at > 0) {
                b.stack.truncate(at);
            }
            i += end;
        } else if next.is_ascii_alphabetic() {
            let end = tag_end(rest);
            let inner = rest[1..end].trim_end_matches('>').trim_end_matches('/');
            let name_end = inner.find(|c: char| c.is_whitespace() || c == '/').unwrap_or(inner.len());
            let tag = inner[..name_end].to_ascii_lowercase();
            i += end;
            if RAW.contains(&tag.as_str()) {
                i += find_close(&html[i..], &tag).unwrap_or(html.len() - i);
                continue;
            }
            b.open(tag, &inner[name_end..]);
        } else {
            b.text("<");
            i += 1;
        }
    }
    Dom { nodes: b.nodes }
}

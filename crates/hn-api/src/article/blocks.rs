//! The article's text as blocks. Inline text flows into the block around
//! it; source line wrapping becomes spaces and only `<br>` breaks a line.
//! Blocks that are mostly link text, such as menus, tables of contents and
//! "related" lists, are dropped.

use super::Block;
use super::dom::Dom;
use super::facts::{BLOCKS, Facts};

/// Blocks kept at most.
const MAX_BLOCKS: usize = 600;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Para,
    Item,
    Quote,
    Heading,
}

struct Flow<'a> {
    dom: &'a Dom,
    facts: &'a Facts,
    out: Vec<Block>,
    buf: String,
    /// Characters of text in `buf`, and of those inside links.
    chars: usize,
    linked: usize,
    /// The article is an `<article>`: those inside it are comments or cards.
    nested: Option<usize>,
}

impl Flow<'_> {
    fn walk(&mut self, id: usize, kind: Kind, link: bool) {
        let node = &self.dom.nodes[id];
        if node.tag.is_empty() {
            let count = node.text.chars().filter(|c| !c.is_whitespace()).count();
            self.chars += count;
            if link {
                self.linked += count;
            }
            self.buf.extend(node.text.chars().map(|c| if c.is_whitespace() { ' ' } else { c }));
            return;
        }
        if self.facts.skip[id] || self.out.len() >= MAX_BLOCKS {
            return;
        }
        let tag = node.tag.as_str();
        if tag == "article" && self.nested.is_some_and(|root| root != id) {
            return;
        }
        let inner = match tag {
            "br" => {
                self.buf.push('\n');
                return;
            }
            "pre" => {
                self.flush(kind);
                let mut code = String::new();
                raw(self.dom, id, &mut code);
                let code = code.trim_matches('\n').trim_end();
                if !code.is_empty() {
                    self.out.push(Block::Code(code.to_string()));
                }
                return;
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => Kind::Heading,
            "li" | "dt" | "dd" => Kind::Item,
            "blockquote" => Kind::Quote,
            "p" if kind == Kind::Heading => Kind::Para,
            _ => kind,
        };
        let block = BLOCKS.contains(&tag);
        if block {
            self.flush(kind);
        }
        for &child in &node.children {
            self.walk(child, inner, link || tag == "a");
        }
        if block {
            self.flush(inner);
        } else if matches!(tag, "td" | "th") {
            self.buf.push(' ');
        }
    }

    /// End the block being collected, unless it is empty or mostly links.
    fn flush(&mut self, kind: Kind) {
        let text = tidy(&std::mem::take(&mut self.buf));
        let (chars, linked) = (std::mem::take(&mut self.chars), std::mem::take(&mut self.linked));
        // Scraps such as "by" or "Chart view" are labels, not text.
        let scrap = kind == Kind::Para && text.split_whitespace().count() < 3 && !text.ends_with(['.', '!', '?', ':']);
        if text.is_empty() || scrap || (kind != Kind::Heading && linked * 2 > chars) {
            return;
        }
        let block = match kind {
            Kind::Para => Block::Para(text),
            Kind::Item => Block::Item(text),
            Kind::Quote => Block::Quote(text),
            Kind::Heading => Block::Heading(text),
        };
        // A heading right after a heading had nothing but media under it.
        if matches!(self.out.last(), Some(Block::Heading(_))) && matches!(block, Block::Heading(_)) {
            self.out.pop();
        }
        if self.out.last() != Some(&block) {
            self.out.push(block);
        }
    }
}

/// The text inside `id` as written, for code.
fn raw(dom: &Dom, id: usize, out: &mut String) {
    for &child in &dom.nodes[id].children {
        let node = &dom.nodes[child];
        match node.tag.as_str() {
            "" => out.push_str(&node.text),
            "br" => out.push('\n'),
            _ => raw(dom, child, out),
        }
    }
}

/// Spaces collapsed within each line; empty lines dropped.
fn tidy(text: &str) -> String {
    text.split('\n').map(|line| line.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|line| !line.is_empty()).collect::<Vec<_>>().join("\n")
}

pub fn blocks(dom: &Dom, facts: &Facts, roots: &[usize]) -> Vec<Block> {
    let mut flow = Flow { dom, facts, out: Vec::new(), buf: String::new(), chars: 0, linked: 0, nested: None };
    for &root in roots {
        flow.nested = (dom.nodes[root].tag == "article").then_some(root);
        flow.walk(root, Kind::Para, false);
        flow.flush(Kind::Para);
    }
    // Headings with nothing under them, such as "Related" or "Comments"
    // over a dropped list, end many pages.
    while matches!(flow.out.last(), Some(Block::Heading(_))) {
        flow.out.pop();
    }
    flow.out
}

//! What reading mode knows about each node before scoring: whether it is
//! skipped (by tag, by being hidden, or by the names sites give menus,
//! comments and related stories) and how much text and link text it holds.

use std::sync::LazyLock;

use regex::Regex;

use super::dom::Dom;

/// Elements that are never part of the text.
const SKIP: &[&str] = &[
    "nav", "header", "footer", "aside", "form", "button", "select", "input", "svg", "math", "picture", "img", "video", "audio", "canvas", "object", "embed", "dialog", "menu",
    "template", "head",
];
/// Elements that start a new block of text.
pub const BLOCKS: &[&str] = &[
    "address",
    "article",
    "blockquote",
    "dd",
    "details",
    "div",
    "dl",
    "dt",
    "fieldset",
    "figcaption",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "hr",
    "li",
    "main",
    "ol",
    "p",
    "pre",
    "section",
    "summary",
    "table",
    "tbody",
    "thead",
    "tfoot",
    "tr",
    "ul",
];

static UNLIKELY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"-ad-|ads?|breadcrumb|comment|community|consent|cookie|disqus|gdpr|newsletter|outbrain|pager|pagination|popup|promo|related|recommend|replies|share|sharing|sidebar|social|sponsor|subscribe|taboola|trending|read-?next|more-stories|sr-only|visually-hidden|author-bio").expect("valid regex")
});
/// Names that mark page chrome unless the element holds a real paragraph:
/// some sites put the article in a "header" of their own.
static CHROME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"header|footer|masthead|menu|navbar|nav|navigation|banner|toolbar|skip-link|cta|complementary|contentinfo").expect("valid regex"));
static LIKELY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"article|body|column|content|main|entry|post|story|prose").expect("valid regex"));

/// What scoring learned about each node.
pub struct Facts {
    /// Skipped, with everything inside it.
    pub skip: Vec<bool>,
    /// Characters of text, and of link text, that are not skipped.
    pub text: Vec<usize>,
    pub links: Vec<usize>,
    pub commas: Vec<usize>,
}

impl Facts {
    pub fn link_density(&self, id: usize) -> f32 {
        self.links[id] as f32 / self.text[id].max(1) as f32
    }
}

pub fn facts(dom: &Dom) -> Facts {
    let n = dom.nodes.len();
    // Whether a node holds the page's main element, which keeps its
    // wrappers safe from their names, or a paragraph of real length.
    let (mut holds_main, mut holds_para, mut raw) = (vec![false; n], vec![false; n], vec![0usize; n]);
    for id in (1..n).rev() {
        let node = &dom.nodes[id];
        raw[id] += node.text.len();
        holds_main[id] |= matches!(node.tag.as_str(), "article" | "main") || node.hints.contains("articlebody");
        holds_para[id] |= node.tag == "p" && raw[id] >= 140;
        let parent = node.parent;
        raw[parent] += raw[id];
        holds_main[parent] |= holds_main[id];
        holds_para[parent] |= holds_para[id];
    }
    let mut skip = vec![false; n];
    for id in 1..n {
        let node = &dom.nodes[id];
        let hints = node.hints.as_str();
        let named = !hints.is_empty() && !LIKELY.is_match(hints) && !holds_main[id] && (UNLIKELY.is_match(hints) || (CHROME.is_match(hints) && !holds_para[id]));
        let kept = matches!(node.tag.as_str(), "body" | "html" | "article" | "main");
        skip[id] = skip[node.parent] || node.hidden || SKIP.contains(&node.tag.as_str()) || (named && !kept);
    }
    let (mut text, mut links, mut commas) = (vec![0; n], vec![0; n], vec![0; n]);
    for id in (1..n).rev() {
        if skip[id] {
            continue;
        }
        let node = &dom.nodes[id];
        if node.tag.is_empty() {
            text[id] = node.text.chars().filter(|c| !c.is_whitespace()).count();
            commas[id] = node.text.matches([',', '，']).count();
        }
        if node.tag == "a" {
            links[id] = text[id];
        }
        let parent = node.parent;
        text[parent] += text[id];
        links[parent] += links[id];
        commas[parent] += commas[id];
    }
    Facts { skip, text, links, commas }
}

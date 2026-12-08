//! Which part of a page is the article. Like Firefox's reader view, every
//! paragraph scores its parent and grandparents by length and commas; the
//! best container, less its share of link text, wins, with any siblings
//! that score well too. What [`super::facts`] skips never counts.

use std::sync::LazyLock;

use regex::Regex;

use super::dom::Dom;
use super::facts::{BLOCKS, Facts};

static POSITIVE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"article|body|content|entry|hentry|h-entry|main|page|post|text|blog|story|prose|markdown").expect("valid regex"));
static NEGATIVE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"-ad-|hidden|banner|combx|comment|contact|footer|gdpr|masthead|media|meta|outbrain|promo|related|scroll|share|shoutbox|sidebar|skyscraper|sponsor|shopping|tags|widget",
    )
    .expect("valid regex")
});

/// A container's score before its paragraphs count: by tag and by name.
fn base(dom: &Dom, id: usize) -> f32 {
    let node = &dom.nodes[id];
    let by_tag = match node.tag.as_str() {
        "article" => 10.,
        "div" | "main" => 5.,
        "pre" | "td" | "blockquote" => 3.,
        "address" | "ol" | "ul" | "dl" | "dd" | "dt" | "li" | "form" => -3.,
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "th" => -5.,
        _ => 0.,
    };
    let by_name = if node.hints.is_empty() {
        0.
    } else {
        (if POSITIVE.is_match(&node.hints) { 25. } else { 0. }) - (if NEGATIVE.is_match(&node.hints) { 25. } else { 0. })
    };
    by_tag + by_name
}

/// Whether `id` reads as a paragraph: a `<p>`-like tag, or a container
/// with no blocks inside.
fn paragraph(dom: &Dom, id: usize) -> bool {
    match dom.nodes[id].tag.as_str() {
        "p" | "pre" | "td" | "blockquote" => true,
        "div" | "section" => !dom.nodes[id].children.iter().any(|&c| BLOCKS.contains(&dom.nodes[c].tag.as_str())),
        _ => false,
    }
}

/// The nodes that hold the article, in document order.
pub fn article(dom: &Dom, facts: &Facts) -> Vec<usize> {
    let mut score: Vec<Option<f32>> = vec![None; dom.nodes.len()];
    for id in 1..dom.nodes.len() {
        if facts.skip[id] || facts.text[id] < 25 || !paragraph(dom, id) {
            continue;
        }
        let points = 1. + facts.commas[id] as f32 + (facts.text[id] as f32 / 100.).min(3.);
        let mut up = dom.nodes[id].parent;
        for level in 0..5 {
            if up == 0 {
                break;
            }
            let divider = match level {
                0 => 1.,
                1 => 2.,
                _ => level as f32 * 3.,
            };
            *score[up].get_or_insert_with(|| base(dom, up)) += points / divider;
            up = dom.nodes[up].parent;
        }
    }
    let ranked = |id: usize| score[id].map(|s| s * (1. - facts.link_density(id)));
    let mut order: Vec<(usize, f32)> = (1..dom.nodes.len()).filter_map(|id| ranked(id).map(|s| (id, s))).collect();
    order.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let Some(&(mut best, top)) = order.first() else {
        return vec![0];
    };
    // An article split across cousin containers, each scoring about as
    // well as the best: their nearest common ancestor holds it all.
    let alike = |id: usize| dom.nodes[id].tag == dom.nodes[best].tag && dom.nodes[id].class == dom.nodes[best].class;
    let rivals: Vec<usize> = order.iter().skip(1).take(4).filter(|&&(id, s)| s >= top * 0.75 && alike(id)).map(|&(id, _)| id).collect();
    if rivals.len() >= 2 {
        let mut up = dom.nodes[best].parent;
        while up != 0 {
            if rivals.iter().filter(|&&r| within(dom, r, up)).count() >= 2 {
                best = up;
                break;
            }
            up = dom.nodes[up].parent;
        }
    }
    let parent = dom.nodes[best].parent;
    // Text is often split across sibling containers; keep those that read
    // like the article too.
    dom.nodes[parent]
        .children
        .iter()
        .copied()
        .filter(|&id| {
            if id == best {
                return true;
            }
            if facts.skip[id] || dom.nodes[id].tag.is_empty() {
                return false;
            }
            let density = facts.link_density(id);
            ranked(id).is_some_and(|s| s >= (top * 0.2).max(10.)) || (dom.nodes[id].tag == "p" && density < 0.25 && facts.text[id] > 80)
        })
        .collect()
}

/// Whether `node` is inside `ancestor`.
fn within(dom: &Dom, mut node: usize, ancestor: usize) -> bool {
    while node != 0 {
        if node == ancestor {
            return true;
        }
        node = dom.nodes[node].parent;
    }
    false
}

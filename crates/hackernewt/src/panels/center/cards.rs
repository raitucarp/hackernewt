//! A post as a framed masonry card, shared by the Profile, Saved and
//! Domain pages.

use hn_api::Item;

use crate::ui::masonry::{Key, Tile};
use crate::ui::post::{Density, PostCard};
use crate::util::html_cache;

/// `item` as a framed card, with its rough height in lines.
pub fn tile(scope: &str, item: Item) -> Tile {
    let body = item.text.as_deref().map(|t| html_cache::prepared(t).weight).unwrap_or(0);
    let estimate = body + if item.is_comment() { 3 } else { 5 + if item.url.is_some() { 11 } else { 0 } };
    let density = if item.is_comment() { Density::Compact } else { Density::Feed };
    Tile::new(Key::Item(item.id), estimate, PostCard::new(scope, item).density(density).full_text().framed())
}

//! The **Heated** badge: a story whose comments far outrun its points, the
//! usual sign of an argument rather than applause.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{SharedString, div};
use hn_api::Item;

use crate::ui::chip::{Chip, Tone};
use crate::ui::icons::AppIcon;

/// Comments a story needs before it can count as heated.
const MIN_COMMENTS: i64 = 40;

/// More than five comments for every four points, on a story with plenty.
pub fn is_heated(item: &Item) -> bool {
    item.title.is_some() && item.descendants >= MIN_COMMENTS && item.descendants * 4 > item.score.max(1) * 5
}

/// The badge, with a tooltip giving the numbers.
pub fn tag(item: &Item, key: &SharedString) -> Option<impl IntoElement + use<>> {
    if !is_heated(item) {
        return None;
    }
    let tip: SharedString = format!("Heated: {} comments on {} points. Comments far outrunning points usually mean an argument.", item.descendants, item.score).into();
    Some(
        div()
            .id(SharedString::from(format!("{key}-heated")))
            .flex_none()
            .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            .child(Chip::new("Heated", Tone::Rose).icon(AppIcon::Flame)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn story(score: i64, descendants: i64) -> Item {
        Item { title: Some("A story".into()), score, descendants, ..Default::default() }
    }

    #[test]
    fn comments_must_outrun_points() {
        assert!(is_heated(&story(90, 240)));
        assert!(!is_heated(&story(300, 240)));
        assert!(!is_heated(&story(5, 30)));
    }
}

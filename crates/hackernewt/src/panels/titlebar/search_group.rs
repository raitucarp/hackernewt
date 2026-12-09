//! Results by thread: with "By thread" on, hits from the same story sit
//! together, in the order each story first matched, under a heading with
//! the thread's title and how many of its posts matched. The hits are
//! reordered in place, so the arrow keys walk them as drawn.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};
use hn_api::ItemId;
use hn_api::algolia::{SearchHit, SearchResponse};

use super::search::SearchBox;
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};

/// The story a hit belongs to (itself for a story).
fn thread(hit: &SearchHit) -> Option<ItemId> {
    hit.story_id.or_else(|| hit.id())
}

/// Put hits of the same story together, keeping the order stories first
/// appear in and the order within each.
pub(super) fn group(hits: &mut [SearchHit]) {
    let mut order: Vec<Option<ItemId>> = Vec::new();
    for hit in hits.iter() {
        if !order.contains(&thread(hit)) {
            order.push(thread(hit));
        }
    }
    hits.sort_by_key(|hit| order.iter().position(|t| *t == thread(hit)));
}

/// For the hit at `ix`: its group's title and size when a heading starts
/// there (the group has a comment), and whether it sits under one.
pub(super) fn heading(hits: &[SearchHit], ix: usize) -> (Option<(String, usize)>, bool) {
    let key = thread(&hits[ix]);
    let start = hits[..ix].iter().rposition(|h| thread(h) != key).map_or(0, |i| i + 1);
    let size = hits[start..].iter().take_while(|h| thread(h) == key).count();
    let headed = hits[start..start + size].iter().any(SearchHit::is_comment);
    let title = (headed && start == ix).then(|| (hits[ix].display_title().to_string(), size));
    (title, headed)
}

impl SearchBox {
    /// `results` as the box shows them: grouped when By thread is on.
    pub(super) fn arranged(&self, mut results: SearchResponse) -> SearchResponse {
        if self.choices.threads {
            group(&mut results.hits);
        }
        results
    }
}

/// The heading over a group.
pub(super) fn title(text: String, size: usize, p: &Palette) -> AnyElement {
    let count = if size == 1 { "1 match".to_string() } else { format!("{size} matches") };
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(14.))
        .pt(px(10.))
        .pb(px(4.))
        .child(glyph(AppIcon::Thread, 13., p.ember))
        .child(div().flex_1().min_w_0().truncate().text_xs().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.text).child(text))
        .child(div().flex_none().text_xs().text_color(p.subtle).child(count))
        .into_any_element()
}

/// The header's switch.
pub(super) fn toggle(search: &SearchBox, p: &Palette, cx: &mut Context<SearchBox>) -> AnyElement {
    let on = search.choices.threads;
    super::search_header::tab("search-threads", "By thread", on, p).on_click(cx.listener(|this, _, _, cx| this.choose(|c| c.threads = !c.threads, cx))).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(id: ItemId, story: ItemId, comment: bool) -> SearchHit {
        let tags = vec![if comment { "comment" } else { "story" }.to_string()];
        SearchHit {
            object_id: id.to_string(),
            story_id: Some(story),
            story_title: Some(format!("S{story}")),
            title: (!comment).then(|| format!("S{story}")),
            tags,
            ..Default::default()
        }
    }

    #[test]
    fn threads_stay_together_in_first_seen_order() {
        let mut hits = vec![hit(1, 1, false), hit(11, 2, true), hit(12, 1, true), hit(13, 2, true), hit(3, 3, false)];
        group(&mut hits);
        assert_eq!(hits.iter().map(|h| h.object_id.as_str()).collect::<Vec<_>>(), ["1", "12", "11", "13", "3"]);
        assert_eq!(heading(&hits, 0), (Some(("S1".into(), 2)), true));
        assert_eq!(heading(&hits, 1), (None, true));
        assert_eq!(heading(&hits, 2), (Some(("S2".into(), 2)), true));
        assert_eq!(heading(&hits, 4), (None, false));
    }
}

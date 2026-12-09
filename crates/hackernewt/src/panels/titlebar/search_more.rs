//! More results: the list shows 24 at a time. The row under them (or Down
//! on the last result) adds the next 24 in place, and the highlight
//! carries on into them.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};
use hn_api::algolia::{SearchQuery, SearchResponse};

use super::search::SearchBox;
use crate::state::AppState;
use crate::theme::Palette;
use crate::ui::icons::{AppIcon, glyph};
use crate::util::format;

/// Results asked for at a time.
const PER_PAGE: u32 = 24;

/// Whether there's a page after the ones shown.
pub(super) fn has_more(results: &SearchResponse) -> bool {
    results.page + 1 < results.pages && !results.hits.is_empty()
}

/// Add `next` (the following page) to `shown`; the index of its first hit.
fn append(shown: &mut SearchResponse, next: SearchResponse) -> usize {
    let first = shown.hits.len();
    shown.hits.extend(next.hits);
    shown.page = next.page;
    shown.pages = next.pages;
    first
}

impl SearchBox {
    /// The request for the first page of `text`, with the box's choices.
    pub(super) fn ask(&self, text: &str) -> SearchQuery {
        let words = super::search_words::parse(text);
        let choices = &self.choices;
        let mut query = choices.kind.tags().iter().fold(SearchQuery::new(words.text).sort(choices.sort), |q, tag| q.tag(*tag)).per_page(PER_PAGE);
        if let Some(name) = words.author {
            query = query.author(name);
        }
        match choices.since.secs() {
            Some(secs) => query.since(hn_cache::now() - secs),
            None => query,
        }
    }

    /// Ask for the next page, added under the results shown. With
    /// `advance`, highlight its first result.
    pub(super) fn show_more(&mut self, advance: bool, cx: &mut Context<Self>) {
        let (Some(results), Some(asked)) = (&self.results, &self.asked) else { return };
        let local = self.local;
        if self.more.is_some() || !has_more(results) || (crate::ui::offline_note::offline(cx) && !local) {
            return;
        }
        let hub = AppState::hub(cx).clone();
        let request = asked.clone().page(results.page + 1);
        self.more = Some(cx.spawn(async move |this, cx| {
            let response = if local { hub.search_local(request).await } else { hub.search(request).await };
            let _ = this.update(cx, |this, cx| {
                this.more = None;
                // On failure the row stays, so a click asks again.
                if let (Some(shown), Some(next)) = (this.results.as_mut(), response) {
                    let first = append(shown, next);
                    if this.choices.threads {
                        super::search_group::group(&mut shown.hits);
                    }
                    if advance && first < shown.hits.len() {
                        this.selected = Some(first);
                        this.rows_scroll.scroll_to_item(first);
                    }
                }
                cx.notify();
            });
        }));
        cx.notify();
    }
}

/// The row under the results while there are more.
pub(super) fn row(search: &SearchBox, results: &SearchResponse, p: &Palette, cx: &mut Context<SearchBox>) -> Option<AnyElement> {
    if !has_more(results) {
        return None;
    }
    let offline = crate::ui::offline_note::offline(cx) && !search.local;
    let label = match (search.more.is_some(), offline) {
        (true, _) => "Loading more…",
        (false, true) => "More results once Hacker News answers",
        (false, false) => "Show more results",
    };
    let count = format!("{} of {}", results.hits.len(), format::compact(results.total as i64));
    Some(
        div()
            .id("search-more")
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(14.))
            .py(px(12.))
            .when(!offline && search.more.is_none(), |el| el.cursor_pointer().hover(|el| el.bg(p.surface_hover)).on_click(cx.listener(|this, _, _, cx| this.show_more(false, cx))))
            .child(glyph(if offline { AppIcon::Offline } else { AppIcon::Plus }, 15., if offline { p.muted } else { p.ember }))
            .child(div().flex_1().text_sm().font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(if offline { p.muted } else { p.text }).child(label))
            .child(div().text_xs().text_color(p.subtle).child(count))
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use hn_api::algolia::SearchHit;

    fn page(ids: &[u32], page: u32, pages: u32) -> SearchResponse {
        let hits = ids.iter().map(|id| SearchHit { object_id: id.to_string(), ..Default::default() }).collect();
        SearchResponse { hits, total: 60, page, pages, ..Default::default() }
    }

    #[test]
    fn pages_add_up_in_place() {
        let mut shown = page(&[1, 2], 0, 3);
        assert!(has_more(&shown));
        assert_eq!(append(&mut shown, page(&[3, 4], 1, 3)), 2);
        assert_eq!(shown.hits.len(), 4);
        assert!(has_more(&shown));
        append(&mut shown, page(&[5], 2, 3));
        assert!(!has_more(&shown), "the last page is in");
    }
}

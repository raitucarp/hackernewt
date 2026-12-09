//! Offline search: while HackerNewt can't reach Hacker News, the box
//! searches the posts already on this computer (every story and comment
//! loaded lately, and saved threads), with the same words, `by:name`,
//! kind and date. The count line says the results come from here; back
//! online, the search runs again against everything.

use gpui_kit::Context;
use hn_api::algolia::SearchQuery;

use super::search::{DEBOUNCE, SearchBox};
use crate::state::AppState;

impl SearchBox {
    /// Answer `query` from the cache. Nothing found reads as search that
    /// couldn't run, which says why and offers saved posts.
    pub(super) fn search_here(&mut self, query: SearchQuery, cx: &mut Context<Self>) {
        let hub = AppState::hub(cx).clone();
        self.loading = true;
        self.pending = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(DEBOUNCE).await;
            let response = hub.search_local(query).await.filter(|found| !found.hits.is_empty());
            let _ = this.update(cx, |this, cx| {
                this.loading = false;
                this.local = true;
                this.failed = response.is_none();
                this.results = response.map(|r| this.arranged(r));
                this.open = true;
                cx.notify();
            });
        }));
        cx.notify();
    }
}

/// The count line for results found on this computer.
pub(super) fn count(total: u64) -> String {
    let n = crate::util::format::compact(total as i64);
    format!("{n} {} on this computer · offline", if total == 1 { "post" } else { "posts" })
}

#[cfg(test)]
mod tests {
    #[test]
    fn says_where_results_come_from() {
        assert_eq!(super::count(1), "1 post on this computer · offline");
        assert_eq!(super::count(12), "12 posts on this computer · offline");
    }
}

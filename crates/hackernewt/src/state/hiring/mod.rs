//! The Who is hiring board: the newest "Ask HN: Who is hiring?" thread
//! (posted by `whoishiring` at the start of each month), read once per
//! session through Algolia, one posting per top-level comment.

mod parse;

pub use parse::Posting;

use gpui_kit::{App, BorrowAppContext as _, Global};
use hn_api::ItemId;
use hn_api::algolia::{SearchQuery, SearchSort, SearchTag};

use super::AppState;

#[derive(Debug, Clone, PartialEq)]
pub enum Board {
    Loading,
    Failed,
    Ready { thread: ItemId, title: String, postings: Vec<Posting> },
}

#[derive(Default)]
pub struct Hiring(Option<Board>);

impl Global for Hiring {}

/// The board as it stands; asking starts loading it the first time.
pub fn board(cx: &mut App) -> Board {
    match cx.try_global::<Hiring>().and_then(|h| h.0.clone()) {
        Some(board) => board,
        None => {
            load(cx);
            Board::Loading
        }
    }
}

/// Read the newest thread again.
pub fn load(cx: &mut App) {
    set(Board::Loading, cx);
    let threads = AppState::hub(cx).search(SearchQuery::new("Who is hiring").sort(SearchSort::Date).tag(SearchTag::Story).author("whoishiring").per_page(10));
    cx.spawn(async move |cx| {
        let thread = threads.await.and_then(|found| found.hits.into_iter().find(|h| h.display_title().to_lowercase().starts_with("ask hn: who is hiring")));
        let Some((id, title)) = thread.and_then(|h| Some((h.id()?, h.display_title().to_string()))) else {
            cx.update(|cx| set(Board::Failed, cx));
            return;
        };
        let query = SearchQuery::new("").sort(SearchSort::Date).tag(SearchTag::Comment).in_story(id).per_page(1000);
        let comments = cx.update(|cx| AppState::hub(cx).search(query)).await;
        cx.update(|cx| {
            let Some(found) = comments else { return set(Board::Failed, cx) };
            let postings = found
                .hits
                .iter()
                .filter(|h| h.parent_id == Some(id))
                .filter_map(|h| parse::posting(h.id()?, h.author.as_deref().unwrap_or_default(), h.created_at_i, h.comment_text.as_deref()?))
                .collect();
            set(Board::Ready { thread: id, title, postings }, cx);
        });
    })
    .detach();
}

fn set(board: Board, cx: &mut App) {
    cx.update_default_global::<Hiring, _>(|h, _| h.0 = Some(board));
}

/// What the board shows: the filter box's words and the switches.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Filter {
    pub words: Vec<String>,
    pub remote: bool,
    pub onsite: bool,
    pub visa: bool,
}

impl Filter {
    pub fn keeps(&self, p: &Posting) -> bool {
        (!self.remote || p.remote) && (!self.onsite || p.onsite) && (!self.visa || p.visa) && self.words.iter().all(|w| p.hay.contains(w.as_str()))
    }
}

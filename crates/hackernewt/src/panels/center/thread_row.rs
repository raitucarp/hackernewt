//! The rows of a thread, top to bottom.

use hn_api::ItemId;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Row {
    Ancestor(ItemId),
    Focus,
    /// A poll's options, with bars and votes.
    Poll,
    /// How the story's points and comments grew.
    Trend,
    /// Earlier threads about the same link.
    Discussed,
    /// Other stories on the same subject.
    Related,
    Composer,
    Header,
    /// The first `shown` direct replies, as one masonry.
    Replies,
    /// Reaching this row reveals the next page of replies.
    More,
    /// While finding: a comment that matched.
    Match(ItemId),
    /// Reading mode: the story's linked article, or a bar to open it.
    Article,
    /// After every reply: the next story in the feed (see `thread_next`).
    Next,
}

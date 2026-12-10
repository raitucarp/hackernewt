//! # hn-cache
//!
//! Everything fetched in real time is persisted locally so the app starts
//! instantly and works offline:
//!
//! * **Structured** data (items, users, story lists, link previews,
//!   settings, saved jobs, score history, articles of saved stories) lives in an embedded ACID [redb] database in the
//!   OS *local data* directory, serialized as JSON with a fetch timestamp
//!   ([`Stamped`]) so callers can apply stale-while-revalidate.
//! * **Unstructured** blobs (avatars, preview images) live as files in the
//!   OS *cache* directory, named by a SHA-256 of their key ([`MediaCache`]).
//! * [`prune`] keeps both bounded.

// redb's errors are large by design and every call site here is cold I/O,
// so boxing them would cost an allocation for no measurable gain.
#![allow(clippy::result_large_err)]

mod active;
mod article_search;
mod articles;
pub mod clear;
mod entry;
mod error;
pub mod front_page;
pub mod history;
mod kept;
mod local_search;
mod media;
mod migrate;
mod paths;
pub mod prune;
mod reads;
mod store;
mod tables;
pub mod thread_search;

pub use article_search::ArticleHit;
pub use entry::{Stamped, now};
pub use error::{CacheError, Result};
pub use front_page::FrontPage;
pub use history::Sample;
pub use media::{MediaCache, MediaKind};
pub use paths::AppPaths;
pub use reads::ReadMark;
pub use store::CacheStore;

//! # hn-sync
//!
//! The data engine behind the UI. A [`Hub`] owns a dedicated multi-threaded
//! Tokio runtime (threads named `hn-sync-*`), the API client and the local
//! cache. Every public method runs on that runtime and returns a
//! runtime-agnostic future or a [`flume`] receiver, so a GUI executor can
//! await results without ever blocking its own thread.
//!
//! Caching strategy (stale-while-revalidate):
//! 1. the UI asks for cached data first and renders it immediately;
//! 2. the hub fetches fresh data, writes it through to the cache, and
//!    returns it;
//! 3. live SSE streams push list/updates changes, which are also cached.

// Opening the cache returns hn-cache's error, which carries redb's large
// errors; see the note in hn-cache.
#![allow(clippy::result_large_err)]

mod cache;
mod fetch;
mod hub;
mod inbox;
mod jobs;
mod live;
mod media;
mod online;
mod release;
mod saved;
mod sync;

pub use cache::CacheUsage;
pub use hn_api::release::Release;
pub use hn_api::sse::{Snapshot, StreamStatus};
pub use hub::{Hub, HubError};
pub use inbox::{Replies, WATCHED as INBOX_WATCHED};
pub use jobs::JobEntry;
pub use media::PreviewCard;
pub use sync::SyncMode;

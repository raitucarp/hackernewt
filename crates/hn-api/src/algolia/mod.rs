//! Full-text search via <https://hn.algolia.com/api>.

mod client;
pub mod local;
mod model;
mod query;

pub use client::search;
pub use model::{SearchHit, SearchResponse};
pub use query::{SearchQuery, SearchSort, SearchTag};

//! # hn-api
//!
//! A ready-to-use wrapper around the official Hacker News API
//! (<https://github.com/hackernews/api>) plus the Algolia search API
//! (<https://hn.algolia.com/api>).
//!
//! * [`HnClient`] – one-shot REST calls (items, users, story lists, updates).
//! * [`sse`] – real-time Firebase streams over Server-Sent Events.
//! * [`algolia`] – full-text search.
//! * [`opengraph`] – link-preview metadata for story URLs.
//! * [`avatar`] – DiceBear avatar URLs for usernames.
//! * [`avatar_options`] – per-style DiceBear options, from each style's schema.
//! * [`release`] – the newest HackerNewt release, for the update notice.
//! * [`web`] – signed-in actions (vote, reply) on the HN website.
//! * [`fixture`] – demo data served in place of the network.
//! * [`reach`] – whether Hacker News answers (online or offline).

pub mod algolia;
pub mod article;
pub mod avatar;
pub mod avatar_options;
mod client;
pub mod endpoints;
mod error;
pub mod fixture;
pub mod model;
pub mod opengraph;
pub mod reach;
pub mod release;
pub mod sse;
pub mod web;

pub use client::HnClient;
pub use error::{ApiError, Result};
pub use model::{Item, ItemId, ItemKind, StoryList, Updates, User};

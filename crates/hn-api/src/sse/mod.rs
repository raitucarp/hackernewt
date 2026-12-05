//! Real-time Firebase streams over Server-Sent Events.
//!
//! Firebase's REST API streams any location when it is requested with
//! `Accept: text/event-stream`. The server first sends a `put` with the whole
//! value at path `/`, then `put`/`patch` events for every change, plus
//! periodic `keep-alive` events. This module turns that protocol into a
//! [`futures::Stream`] of complete, typed snapshots:
//!
//! * [`parser`] – a byte-level SSE frame parser.
//! * [`event`] – Firebase event decoding (`put`, `patch`, …).
//! * [`tree`] – applies events to a local JSON tree.
//! * [`stream`] – connection, reconnection with backoff, typed snapshots.

pub mod event;
pub mod parser;
pub mod stream;
pub mod tree;

pub use event::FirebaseEvent;
pub use stream::{Snapshot, StreamStatus, watch, watch_typed};

//! Firebase streaming event types.

use serde::Deserialize;
use serde_json::Value;

use super::parser::SseMessage;
use crate::error::{ApiError, Result};

/// A decoded Firebase REST streaming event.
#[derive(Debug, Clone, PartialEq)]
pub enum FirebaseEvent {
    /// Replace the value at `path` with `data`.
    Put {
        path: String,
        data: Value,
    },
    /// Merge the children of `data` into the value at `path`.
    Patch {
        path: String,
        data: Value,
    },
    KeepAlive,
    /// The server refused the location (e.g. security rules).
    Cancel(String),
    /// The credential expired; the stream must be reopened.
    AuthRevoked,
}

#[derive(Deserialize)]
struct Payload {
    path: String,
    data: Value,
}

impl FirebaseEvent {
    pub fn decode(msg: &SseMessage) -> Result<Self> {
        let payload = || -> Result<Payload> { serde_json::from_str(&msg.data).map_err(|e| ApiError::BadEvent(e.to_string())) };
        Ok(match msg.event.as_str() {
            "put" => {
                let p = payload()?;
                FirebaseEvent::Put { path: p.path, data: p.data }
            }
            "patch" => {
                let p = payload()?;
                FirebaseEvent::Patch { path: p.path, data: p.data }
            }
            "keep-alive" => FirebaseEvent::KeepAlive,
            "cancel" => FirebaseEvent::Cancel(msg.data.clone()),
            "auth_revoked" => FirebaseEvent::AuthRevoked,
            other => return Err(ApiError::BadEvent(format!("unknown event `{other}`"))),
        })
    }
}

use serde::{Deserialize, Serialize};

use super::ItemId;

/// Recently changed items and profiles (`/v0/updates`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Updates {
    #[serde(default)]
    pub items: Vec<ItemId>,
    #[serde(default)]
    pub profiles: Vec<String>,
}

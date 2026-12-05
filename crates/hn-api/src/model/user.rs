use serde::{Deserialize, Serialize};

use super::ItemId;

/// A Hacker News account. Ids are case-sensitive usernames.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct User {
    pub id: String,
    /// Account creation date, Unix seconds.
    #[serde(default)]
    pub created: i64,
    #[serde(default)]
    pub karma: i64,
    /// Self-description, HTML.
    #[serde(default)]
    pub about: Option<String>,
    /// Stories, polls and comments, newest first.
    #[serde(default)]
    pub submitted: Vec<ItemId>,
}

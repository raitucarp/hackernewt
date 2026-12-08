//! redb table layout. Values are JSON-encoded [`crate::Stamped`] records.

use redb::TableDefinition;

/// Item id → `Stamped<Item>`.
pub const ITEMS: TableDefinition<u64, &[u8]> = TableDefinition::new("items");
/// Username → `Stamped<User>`.
pub const USERS: TableDefinition<&str, &[u8]> = TableDefinition::new("users");
/// List key (`topstories`) → `Stamped<Vec<ItemId>>`.
pub const LISTS: TableDefinition<&str, &[u8]> = TableDefinition::new("lists");
/// Page URL → `Stamped<LinkPreview>`.
pub const PREVIEWS: TableDefinition<&str, &[u8]> = TableDefinition::new("previews");
/// Setting name → JSON value.
pub const SETTINGS: TableDefinition<&str, &[u8]> = TableDefinition::new("settings");
/// Saved job id → saved-at Unix seconds.
pub const SAVED_JOBS: TableDefinition<u64, i64> = TableDefinition::new("saved_jobs");
/// Story id → JSON `Vec<Sample>` (points and comments over time).
pub const HISTORY: TableDefinition<u64, &[u8]> = TableDefinition::new("history");
/// Story id → JSON `ReadMark` (last visit and comments seen).
pub const READS: TableDefinition<u64, &[u8]> = TableDefinition::new("reads");
/// Page URL → JSON `{story, article}`: reading mode's text of saved stories.
pub const ARTICLES: TableDefinition<&str, &[u8]> = TableDefinition::new("articles");
/// Saved story or comment id → nothing: their threads outlive pruning.
pub const KEPT: TableDefinition<u64, ()> = TableDefinition::new("kept");

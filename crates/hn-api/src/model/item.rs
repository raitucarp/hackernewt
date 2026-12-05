use serde::{Deserialize, Serialize};

/// Items are identified by a monotonically increasing integer.
pub type ItemId = u64;

/// The `type` field of an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ItemKind {
    #[default]
    Story,
    Comment,
    Job,
    Poll,
    Pollopt,
}

/// Stories, comments, jobs, Ask HNs, polls and poll options are all items.
///
/// Every field except `id` is optional in the API; defaults are applied so
/// the rest of the app never deals with `Option` for counters and lists.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Item {
    pub id: ItemId,
    #[serde(default)]
    pub deleted: bool,
    #[serde(rename = "type", default)]
    pub kind: ItemKind,
    #[serde(default)]
    pub by: Option<String>,
    /// Creation date, Unix seconds.
    #[serde(default)]
    pub time: i64,
    /// HTML body of a comment, story, poll or job.
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub dead: bool,
    #[serde(default)]
    pub parent: Option<ItemId>,
    #[serde(default)]
    pub poll: Option<ItemId>,
    #[serde(default)]
    pub kids: Vec<ItemId>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub score: i64,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub parts: Vec<ItemId>,
    /// Total comment count for stories and polls.
    #[serde(default)]
    pub descendants: i64,
}

impl Item {
    pub fn is_visible(&self) -> bool {
        !self.deleted && !self.dead
    }

    pub fn author(&self) -> &str {
        self.by.as_deref().unwrap_or("[deleted]")
    }

    pub fn title(&self) -> &str {
        self.title.as_deref().unwrap_or_default()
    }

    pub fn is_comment(&self) -> bool {
        self.kind == ItemKind::Comment
    }

    /// Host part of the story URL without a leading `www.`.
    pub fn domain(&self) -> Option<String> {
        let parsed = url::Url::parse(self.url.as_deref()?).ok()?;
        let host = parsed.host_str()?;
        Some(host.trim_start_matches("www.").to_string())
    }

    /// The best link for the item: its external URL or its HN page.
    pub fn link(&self) -> String {
        self.url.clone().unwrap_or_else(|| crate::endpoints::item_web(self.id))
    }
}

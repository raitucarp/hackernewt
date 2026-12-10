use serde::{Deserialize, Serialize};

use crate::model::ItemId;

/// One search result. Stories carry `title`/`url`; comments carry
/// `comment_text` and the `story_*` fields of the story they belong to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct SearchHit {
    #[serde(rename = "objectID")]
    pub object_id: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub points: Option<i64>,
    #[serde(default)]
    pub story_text: Option<String>,
    #[serde(default)]
    pub comment_text: Option<String>,
    #[serde(default)]
    pub num_comments: Option<i64>,
    #[serde(default)]
    pub story_id: Option<ItemId>,
    #[serde(default)]
    pub story_title: Option<String>,
    /// What a comment replies to: its story for a top-level comment.
    #[serde(default)]
    pub parent_id: Option<ItemId>,
    #[serde(default)]
    pub created_at_i: i64,
    #[serde(rename = "_tags", default)]
    pub tags: Vec<String>,
}

impl SearchHit {
    pub fn id(&self) -> Option<ItemId> {
        self.object_id.parse().ok()
    }

    pub fn is_comment(&self) -> bool {
        self.tags.iter().any(|t| t == "comment")
    }

    /// Title for display: the story title, or the parent story's for comments.
    pub fn display_title(&self) -> &str {
        self.title.as_deref().or(self.story_title.as_deref()).unwrap_or("(untitled)")
    }

    /// Body HTML, if any.
    pub fn body(&self) -> Option<&str> {
        self.comment_text.as_deref().or(self.story_text.as_deref())
    }
}

/// A page of results.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct SearchResponse {
    #[serde(default)]
    pub hits: Vec<SearchHit>,
    #[serde(rename = "nbHits", default)]
    pub total: u64,
    #[serde(default)]
    pub page: u32,
    #[serde(rename = "nbPages", default)]
    pub pages: u32,
    #[serde(rename = "processingTimeMS", default)]
    pub processing_ms: u64,
    #[serde(default)]
    pub query: String,
}

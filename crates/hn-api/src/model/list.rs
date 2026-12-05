use serde::{Deserialize, Serialize};

/// The story collections the API publishes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StoryList {
    Top,
    New,
    Best,
    Ask,
    Show,
    Job,
}

impl StoryList {
    pub const ALL: [StoryList; 6] = [StoryList::Top, StoryList::New, StoryList::Best, StoryList::Ask, StoryList::Show, StoryList::Job];

    /// Path segment under `/v0/`.
    pub fn endpoint(self) -> &'static str {
        match self {
            StoryList::Top => "topstories",
            StoryList::New => "newstories",
            StoryList::Best => "beststories",
            StoryList::Ask => "askstories",
            StoryList::Show => "showstories",
            StoryList::Job => "jobstories",
        }
    }

    /// Human label used in navigation.
    pub fn label(self) -> &'static str {
        match self {
            StoryList::Top => "Top Stories",
            StoryList::New => "New Stories",
            StoryList::Best => "Best Stories",
            StoryList::Ask => "Ask HN",
            StoryList::Show => "Show HN",
            StoryList::Job => "Jobs",
        }
    }

    /// Stable key for caches.
    pub fn key(self) -> &'static str {
        self.endpoint()
    }
}

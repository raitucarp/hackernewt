//! What a job seeker narrows by: where they can work, saved posts, YC, and
//! the kind of role; plus free-text search over the parsed title.

use hn_jobs::{Category, WorkMode};
use hn_sync::JobEntry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    All,
    Remote,
    Yc,
    Saved,
}

impl Scope {
    pub const ALL: [Scope; 4] = [Scope::All, Scope::Remote, Scope::Yc, Scope::Saved];

    pub fn label(self) -> &'static str {
        match self {
            Scope::All => "All",
            Scope::Remote => "Remote",
            Scope::Yc => "YC",
            Scope::Saved => "Saved",
        }
    }

    fn accepts(self, entry: &JobEntry) -> bool {
        match self {
            Scope::All => true,
            Scope::Remote => entry.posting.work_mode == Some(WorkMode::Remote),
            Scope::Yc => entry.posting.is_yc(),
            Scope::Saved => entry.saved,
        }
    }
}

pub const CATEGORIES: [Category; 9] =
    [Category::Engineering, Category::Data, Category::Product, Category::Design, Category::Research, Category::Sales, Category::Marketing, Category::Operations, Category::Support];

pub fn category_label(c: Category) -> &'static str {
    match c {
        Category::Engineering => "Engineering",
        Category::Data => "Data",
        Category::Product => "Product",
        Category::Design => "Design",
        Category::Research => "Research",
        Category::Sales => "Sales",
        Category::Marketing => "Marketing",
        Category::Operations => "Operations",
        Category::Support => "Support",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Filters {
    pub scope: Scope,
    pub category: Option<Category>,
}

impl Default for Filters {
    fn default() -> Self {
        Self { scope: Scope::All, category: None }
    }
}

fn matches_query(entry: &JobEntry, words: &[String]) -> bool {
    let haystack = entry.posting.search_text();
    words.iter().all(|w| haystack.contains(w))
}

/// Entries passing the filters whose text contains every query word.
pub fn apply<'a>(entries: &'a [JobEntry], filters: Filters, query: &str) -> Vec<&'a JobEntry> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    entries
        .iter()
        .filter(|e| filters.scope.accepts(e))
        .filter(|e| filters.category.is_none() || e.posting.category == filters.category)
        .filter(|e| matches_query(e, &words))
        .collect()
}

/// Categories present under the current scope and query, with counts.
pub fn category_counts(entries: &[JobEntry], scope: Scope, query: &str) -> Vec<(Category, usize)> {
    let base = apply(entries, Filters { scope, category: None }, query);
    CATEGORIES.iter().map(|c| (*c, base.iter().filter(|e| e.posting.category == Some(*c)).count())).filter(|(_, n)| *n > 0).collect()
}

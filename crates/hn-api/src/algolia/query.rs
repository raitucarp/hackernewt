use crate::endpoints::ALGOLIA_BASE;

/// Ranking: relevance (`search`) or recency (`search_by_date`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SearchSort {
    #[default]
    Relevance,
    Date,
}

/// Algolia `tags` filters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchTag {
    Story,
    Comment,
    AskHn,
    ShowHn,
    Job,
    Poll,
    /// Stories that made the front page.
    FrontPage,
}

impl SearchTag {
    fn as_str(self) -> &'static str {
        match self {
            SearchTag::Story => "story",
            SearchTag::Comment => "comment",
            SearchTag::AskHn => "ask_hn",
            SearchTag::ShowHn => "show_hn",
            SearchTag::Job => "job",
            SearchTag::Poll => "poll",
            SearchTag::FrontPage => "front_page",
        }
    }
}

/// Builder for a search request.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SearchQuery {
    pub text: String,
    pub sort: SearchSort,
    /// OR-ed tag filters; empty means everything.
    pub tags: Vec<SearchTag>,
    pub page: u32,
    pub per_page: u32,
    /// Match the text against story URLs only (stories from a site).
    pub in_urls: bool,
    /// Only posts by this user.
    pub author: Option<String>,
    /// Only posts made at or after this Unix time.
    pub since: Option<i64>,
    /// Only posts made before this Unix time.
    pub until: Option<i64>,
    /// Only this story and the comments in it.
    pub story: Option<crate::model::ItemId>,
}

impl SearchQuery {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), per_page: 20, ..Default::default() }
    }

    pub fn sort(mut self, sort: SearchSort) -> Self {
        self.sort = sort;
        self
    }

    pub fn tag(mut self, tag: SearchTag) -> Self {
        self.tags.push(tag);
        self
    }

    /// Only posts by `name`.
    pub fn author(mut self, name: impl Into<String>) -> Self {
        self.author = Some(name.into());
        self
    }

    /// Only posts made at or after `unix`.
    pub fn since(mut self, unix: i64) -> Self {
        self.since = Some(unix);
        self
    }

    /// Only `id` and the comments in its thread.
    pub fn in_story(mut self, id: crate::model::ItemId) -> Self {
        self.story = Some(id);
        self
    }

    /// Only posts made before `unix`.
    pub fn until(mut self, unix: i64) -> Self {
        self.until = Some(unix);
        self
    }

    /// Look for the text in URLs only, e.g. a domain.
    pub fn in_urls(mut self) -> Self {
        self.in_urls = true;
        self
    }

    pub fn page(mut self, page: u32) -> Self {
        self.page = page;
        self
    }

    pub fn per_page(mut self, n: u32) -> Self {
        self.per_page = n;
        self
    }

    /// Full request URL.
    pub fn url(&self) -> String {
        let path = match self.sort {
            SearchSort::Relevance => "search",
            SearchSort::Date => "search_by_date",
        };
        let mut url = url::Url::parse(&format!("{ALGOLIA_BASE}/{path}")).expect("static URL");
        {
            let mut q = url.query_pairs_mut();
            q.append_pair("query", &self.text);
            q.append_pair("page", &self.page.to_string());
            q.append_pair("hitsPerPage", &self.per_page.to_string());
            if self.in_urls {
                q.append_pair("restrictSearchableAttributes", "url");
            }
            // Comma-separated groups must all match; inside parentheses, any one.
            let mut groups = Vec::new();
            if !self.tags.is_empty() {
                let tags: Vec<_> = self.tags.iter().map(|t| t.as_str()).collect();
                groups.push(format!("({})", tags.join(",")));
            }
            if let Some(name) = &self.author {
                groups.push(format!("author_{name}"));
            }
            if let Some(id) = self.story {
                groups.push(format!("story_{id}"));
            }
            if !groups.is_empty() {
                q.append_pair("tags", &groups.join(","));
            }
            let times: Vec<String> = [self.since.map(|t| format!("created_at_i>={t}")), self.until.map(|t| format!("created_at_i<{t}"))].into_iter().flatten().collect();
            if !times.is_empty() {
                q.append_pair("numericFilters", &times.join(","));
            }
        }
        url.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_url() {
        let url = SearchQuery::new("rust gpui").tag(SearchTag::Story).tag(SearchTag::Comment).url();
        assert!(url.starts_with("https://hn.algolia.com/api/v1/search?query=rust+gpui"));
        assert!(url.contains("tags=%28story%2Ccomment%29"));
        assert!(!url.contains("restrictSearchableAttributes"));
    }

    #[test]
    fn narrows_to_an_author() {
        let url = SearchQuery::new("rust").tag(SearchTag::Story).tag(SearchTag::Comment).author("pg").url();
        assert!(url.contains("tags=%28story%2Ccomment%29%2Cauthor_pg"));
        let url = SearchQuery::new("").author("pg").url();
        assert!(url.contains("tags=author_pg"));
    }

    #[test]
    fn narrows_to_a_time() {
        let url = SearchQuery::new("rust").since(1_700_000_000).url();
        assert!(url.contains("numericFilters=created_at_i%3E%3D1700000000"));
        assert!(!SearchQuery::new("rust").url().contains("numericFilters"));
        let url = SearchQuery::new("").tag(SearchTag::FrontPage).since(10).until(20).url();
        assert!(url.contains("tags=%28front_page%29"));
        assert!(url.contains("numericFilters=created_at_i%3E%3D10%2Ccreated_at_i%3C20"));
    }

    #[test]
    fn searches_urls_for_a_site() {
        let url = SearchQuery::new("example.com").sort(SearchSort::Date).tag(SearchTag::Story).in_urls().url();
        assert!(url.starts_with("https://hn.algolia.com/api/v1/search_by_date?query=example.com"));
        assert!(url.contains("restrictSearchableAttributes=url"));
    }
}

use std::time::Duration;

use super::model::SearchResponse;
use super::query::SearchQuery;
use crate::client::HnClient;
use crate::error::Result;

/// Run a search. An empty query returns an empty response without a request.
pub async fn search(client: &HnClient, query: &SearchQuery) -> Result<SearchResponse> {
    // No words is fine for one person's posts, or a day's front page.
    if query.text.trim().is_empty() && query.author.is_none() && query.story.is_none() && !query.tags.contains(&super::SearchTag::FrontPage) {
        return Ok(SearchResponse::default());
    }
    if client.fixture().is_some() {
        return Ok(client.get_json(&query.url()).await?.unwrap_or_default());
    }
    let sent = client.http().get(query.url()).timeout(Duration::from_secs(10)).send().await;
    client.reach().note(&sent);
    let response = sent?.error_for_status()?;
    Ok(response.json().await?)
}

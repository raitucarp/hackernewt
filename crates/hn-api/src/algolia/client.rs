use std::time::Duration;

use super::model::SearchResponse;
use super::query::SearchQuery;
use crate::client::HnClient;
use crate::error::Result;

/// Run a search. An empty query returns an empty response without a request.
pub async fn search(client: &HnClient, query: &SearchQuery) -> Result<SearchResponse> {
    if query.text.trim().is_empty() {
        return Ok(SearchResponse::default());
    }
    if client.fixture().is_some() {
        return Ok(client.get_json(&query.url()).await?.unwrap_or_default());
    }
    let response = client.http().get(query.url()).timeout(Duration::from_secs(10)).send().await?.error_for_status()?;
    Ok(response.json().await?)
}

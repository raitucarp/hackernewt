//! The newest HackerNewt release on GitHub, for the app's update notice.
//! Only the version and the release page are read: nothing is downloaded.

use serde::Deserialize;

use crate::client::HnClient;
use crate::error::{ApiError, Result};

/// GitHub's newest published, non-prerelease release of HackerNewt.
pub const LATEST: &str = "https://api.github.com/repos/raitucarp/hackernewt/releases/latest";
/// Where every release lives; used when a release page looks wrong.
pub const RELEASES: &str = "https://github.com/raitucarp/hackernewt/releases";

/// A published release.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Release {
    /// The tag, such as `v0.1.4`.
    #[serde(rename = "tag_name")]
    pub tag: String,
    /// The release page, with notes and downloads.
    #[serde(rename = "html_url")]
    page: String,
}

impl Release {
    pub fn new(tag: impl Into<String>, page: impl Into<String>) -> Self {
        Self { tag: tag.into(), page: page.into() }
    }

    /// The version without the leading `v`.
    pub fn version(&self) -> &str {
        self.tag.strip_prefix('v').unwrap_or(&self.tag)
    }

    /// The release page, or the list of releases if the page is not one of
    /// this repository's (the app opens it in a browser).
    pub fn page(&self) -> &str {
        let ours = self.page.strip_prefix(RELEASES).is_some_and(|rest| rest.starts_with('/'));
        if ours { &self.page } else { RELEASES }
    }

    /// Whether this release is newer than the running `version`.
    pub fn is_newer_than(&self, version: &str) -> bool {
        match (parse(self.version()), parse(version)) {
            (Some(latest), Some(running)) => latest > running,
            _ => false,
        }
    }
}

/// `major.minor.patch` as numbers. Pre-releases (`0.2.0-rc.1`) and anything
/// else that is not three numbers give `None`, so they never prompt.
fn parse(version: &str) -> Option<[u64; 3]> {
    let mut parts = version.split('.').map(|part| part.parse::<u64>().ok());
    let numbers = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(numbers)
}

/// Ask GitHub for the newest release.
pub async fn latest(client: &HnClient) -> Result<Release> {
    client.get_json(LATEST).await?.ok_or_else(|| ApiError::NotFound("latest release".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str) -> Release {
        Release::new(tag, format!("{RELEASES}/tag/{tag}"))
    }

    #[test]
    fn only_a_higher_version_is_newer() {
        assert!(release("v0.1.4").is_newer_than("0.1.3"));
        assert!(release("v0.2.0").is_newer_than("0.1.9"));
        assert!(release("v0.1.10").is_newer_than("0.1.9"), "numbers, not text");
        assert!(release("1.0.0").is_newer_than("0.9.9"), "the v is optional");
        assert!(!release("v0.1.3").is_newer_than("0.1.3"));
        assert!(!release("v0.1.2").is_newer_than("0.1.3"));
    }

    #[test]
    fn odd_versions_never_prompt() {
        assert!(!release("v0.2.0-rc.1").is_newer_than("0.1.3"));
        assert!(!release("nightly").is_newer_than("0.1.3"));
        assert!(!release("v0.2").is_newer_than("0.1.3"));
        assert!(!release("v0.2.0.1").is_newer_than("0.1.3"));
    }

    #[test]
    fn reads_githubs_answer() {
        let json = r#"{"tag_name":"v0.1.4","html_url":"https://github.com/raitucarp/hackernewt/releases/tag/v0.1.4","name":"HackerNewt 0.1.4","draft":false}"#;
        let release: Release = serde_json::from_str(json).unwrap();
        assert_eq!(release.version(), "0.1.4");
        assert_eq!(release.page(), "https://github.com/raitucarp/hackernewt/releases/tag/v0.1.4");
    }

    #[test]
    fn a_foreign_page_falls_back_to_the_releases_list() {
        assert_eq!(Release::new("v0.1.4", "https://example.com/hackernewt").page(), RELEASES);
        assert_eq!(Release::new("v0.1.4", "https://github.com/raitucarp/hackernewt/releases-x/v0.1.4").page(), RELEASES);
    }
}

//! The pictures a comment links to: images (a link ending in .png, .jpg,
//! .gif or .webp, or on i.imgur.com) shown inline, and YouTube videos
//! shown as their thumbnail. Everything else stays a plain link.

use std::sync::LazyLock;

use regex::Regex;

static HREF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)href="([^"]+)""#).unwrap());
static YOUTUBE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^https?://(?:www\.|m\.)?(?:youtube\.com/(?:watch\?(?:[^#]*&)?v=|shorts/|embed/|live/)|youtu\.be/)([A-Za-z0-9_-]{11})").unwrap());

/// At most this many pictures under one comment.
pub const MAX: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Media {
    Image(String),
    /// A video: its page, and the picture to show for it.
    Video {
        url: String,
        thumb: String,
    },
}

impl Media {
    /// The page the picture opens.
    pub fn url(&self) -> &str {
        match self {
            Media::Image(url) | Media::Video { url, .. } => url,
        }
    }

    /// The picture to download.
    pub fn picture(&self) -> &str {
        match self {
            Media::Image(url) => url,
            Media::Video { thumb, .. } => thumb,
        }
    }
}

fn image(url: &str) -> bool {
    let path = url.split(['?', '#']).next().unwrap_or_default().to_ascii_lowercase();
    let host = path.split("://").nth(1).and_then(|rest| rest.split('/').next()).unwrap_or_default();
    host == "i.imgur.com" || [".png", ".jpg", ".jpeg", ".gif", ".webp"].iter().any(|ext| path.ends_with(ext))
}

/// The media `html` links to, in order, without repeats.
pub fn find(html: &str) -> Vec<Media> {
    let mut out: Vec<Media> = Vec::new();
    for cap in HREF.captures_iter(html) {
        let url = html_escape::decode_html_entities(&cap[1]).to_string();
        if !url.starts_with("http") {
            continue;
        }
        let media = if let Some(id) = YOUTUBE.captures(&url).map(|c| c[1].to_string()) {
            Media::Video { thumb: format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg"), url }
        } else if image(&url) {
            Media::Image(url)
        } else {
            continue;
        };
        if !out.iter().any(|m| m.url() == media.url()) {
            out.push(media);
        }
        if out.len() == MAX {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_images_and_videos() {
        let html = r#"See <a href="https:&#x2F;&#x2F;example.com&#x2F;shot.PNG?w=2">this</a>, <a href="https://i.imgur.com/abc">imgur</a>,
            <a href="https://example.com/post.html">a page</a> and <a href="https://www.youtube.com/watch?t=3&amp;v=dQw4w9WgXcQ">a talk</a>"#;
        let found = find(html);
        assert_eq!(found[0], Media::Image("https://example.com/shot.PNG?w=2".into()));
        assert_eq!(found[1], Media::Image("https://i.imgur.com/abc".into()));
        assert_eq!(found[2].picture(), "https://i.ytimg.com/vi/dQw4w9WgXcQ/hqdefault.jpg");
        assert_eq!(found.len(), MAX);
    }

    #[test]
    fn short_links_repeats_and_plain_pages() {
        let html = r#"<a href="https://youtu.be/dQw4w9WgXcQ">v</a> <a href="https://youtu.be/dQw4w9WgXcQ">again</a> <a href="https://youtube.com/channel/x">c</a>"#;
        assert_eq!(find(html).len(), 1);
        assert!(find(r#"<a href="https://example.com/png">no</a> <a href="/rel.png">rel</a>"#).is_empty());
    }
}

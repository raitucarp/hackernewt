//! Submitting a story the way the site's own form does: read the `fnid`
//! token from `/submit`, then post the form to `/r`. Hacker News answers a
//! good submission with a redirect to New, and a link it already has with a
//! redirect to that story.

use std::sync::LazyLock;

use regex::Regex;
use reqwest::header::{COOKIE, LOCATION};

use super::{HnWeb, Session, WebError};
use crate::endpoints::HN_WEB;
use crate::model::ItemId;

static FNID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"name=["']fnid["']\s+value=["']([^"']+)["']"#).expect("valid regex"));
static ITEM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"item\?id=(\d+)").expect("valid regex"));

/// What Hacker News did with a submission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Submitted {
    /// Posted; it shows on New.
    Posted,
    /// The link was submitted lately; this is that story.
    Existing(ItemId),
}

/// The submit form's token.
pub fn fnid(html: &str) -> Option<String> {
    FNID.captures(html).map(|cap| cap[1].to_string())
}

/// Phrases HN uses when it turns a submission down, and what to say.
const REFUSALS: &[(&str, &str)] = &[
    ("too fast", "You're submitting too fast. Wait a while, then try again."),
    ("limit title", "Please keep the title to 80 characters."),
    ("too long", "Something is too long: keep the title to 80 characters."),
    ("banned", "Hacker News doesn't accept submissions from that site."),
    ("Please try again", "Hacker News asked to try again: the form may have expired."),
];

/// Read HN's answer to the form: a redirect is success, a page is a refusal.
pub fn outcome(redirected: bool, location: Option<&str>, body: &str) -> Result<Submitted, WebError> {
    if redirected {
        let existing = location.and_then(|to| ITEM.captures(to)).and_then(|cap| cap[1].parse().ok());
        return Ok(existing.map_or(Submitted::Posted, Submitted::Existing));
    }
    if let Some((_, said)) = REFUSALS.iter().find(|(phrase, _)| body.contains(phrase)) {
        return Err(WebError::Rejected((*said).to_string()));
    }
    let short = body.len() < 600;
    Err(WebError::Rejected(if short {
        super::parse::notice(body)
    } else {
        "Hacker News didn't take the submission. Check the title and link, then try again.".into()
    }))
}

impl HnWeb {
    /// Submit a story: `url` for a link, `text` for a question or a note
    /// (both may be given; with a link, the text becomes its first comment).
    pub async fn submit(&self, session: &Session, title: &str, url: &str, text: &str) -> Result<Submitted, WebError> {
        self.online()?;
        let html = self.page(session, "submit").await?;
        let fnid = fnid(&html).ok_or(WebError::Unavailable("submitting"))?;
        let form = [("fnid", fnid.as_str()), ("fnop", "submit-page"), ("title", title), ("url", url), ("text", text)];
        let response = self.http.post(format!("{HN_WEB}/r")).header(COOKIE, format!("user={}", session.cookie)).form(&form).send().await?;
        let redirected = response.status().is_redirection();
        let location = response.headers().get(LOCATION).and_then(|v| v.to_str().ok()).map(str::to_string);
        let body = if redirected { String::new() } else { response.text().await.unwrap_or_default() };
        outcome(redirected, location.as_deref(), &body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_form_token() {
        let html = r#"<form action="/r" method="post"><input type="hidden" name="fnid" value="Ab3xYz"><input type="hidden" name="fnop" value="submit-page">"#;
        assert_eq!(fnid(html).as_deref(), Some("Ab3xYz"));
        assert_eq!(fnid("<form></form>"), None);
    }

    #[test]
    fn redirects_mean_posted_or_already_there() {
        assert_eq!(outcome(true, Some("newest"), "").unwrap(), Submitted::Posted);
        assert_eq!(outcome(true, Some("item?id=8863"), "").unwrap(), Submitted::Existing(8863));
    }

    #[test]
    fn pages_are_refusals() {
        let err = outcome(false, None, "You're posting too fast. Please slow down.").unwrap_err();
        assert_eq!(err.to_string(), "Hacker News said: You're submitting too fast. Wait a while, then try again.");
        assert!(outcome(false, None, "Unknown.").is_err());
    }
}

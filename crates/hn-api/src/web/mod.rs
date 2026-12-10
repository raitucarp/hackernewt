//! Signed-in actions on the Hacker News website, which has no write API:
//! log in for a session cookie, then vote, reply and submit (see
//! [`submit`]) the way the site's own forms do. Only the cookie is kept;
//! the password is used once.

mod parse;
mod submit;

use std::time::Duration;

use reqwest::header::{COOKIE, LOCATION, SET_COOKIE};
use reqwest::redirect::Policy;
use thiserror::Error;

use crate::endpoints::HN_WEB;
use crate::model::ItemId;
pub use parse::VoteHow;
pub use submit::Submitted;

#[derive(Debug, Error)]
pub enum WebError {
    #[error("{0}")]
    Login(&'static str),
    #[error("your Hacker News session expired; sign in again")]
    SignedOut,
    #[error("Hacker News did not offer {0} for this item")]
    Unavailable(&'static str),
    #[error("Hacker News said: {0}")]
    Rejected(String),
    #[error("network error: {0}")]
    Http(#[from] reqwest::Error),
}

/// The `user` cookie: `name&token`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    cookie: String,
}

impl Session {
    pub fn from_cookie(cookie: impl Into<String>) -> Option<Self> {
        let cookie = cookie.into();
        let (name, token) = cookie.split_once('&')?;
        (!name.is_empty() && !token.is_empty()).then_some(Self { cookie })
    }

    pub fn user(&self) -> &str {
        self.cookie.split('&').next().unwrap_or_default()
    }

    /// The raw cookie value, for saving.
    pub fn cookie(&self) -> &str {
        &self.cookie
    }
}

/// Cheap to clone. Redirects are not followed: they are how HN says "ok".
#[derive(Clone)]
pub struct HnWeb {
    http: reqwest::Client,
    /// Demo mode: nothing is sent to Hacker News.
    offline: bool,
}

impl Default for HnWeb {
    fn default() -> Self {
        Self::new()
    }
}

impl HnWeb {
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .user_agent(concat!("HackerNewt/", env!("CARGO_PKG_VERSION")))
            .redirect(Policy::none())
            .timeout(Duration::from_secs(20))
            .build()
            .expect("TLS backend available");
        Self { http, offline: false }
    }

    /// A client that refuses to sign in, vote, reply or submit (demo mode).
    pub fn offline() -> Self {
        Self { offline: true, ..Self::new() }
    }

    fn online(&self) -> Result<(), WebError> {
        if self.offline { Err(WebError::Login("Demo mode never talks to Hacker News")) } else { Ok(()) }
    }

    pub async fn login(&self, acct: &str, pw: &str) -> Result<Session, WebError> {
        self.online()?;
        let form = [("acct", acct), ("pw", pw), ("goto", "news")];
        let response = self.http.post(format!("{HN_WEB}/login")).form(&form).send().await?;
        let cookie = response
            .headers()
            .get_all(SET_COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .find_map(|v| v.strip_prefix("user=").map(|rest| rest.split(';').next().unwrap_or_default().to_string()));
        match cookie.and_then(Session::from_cookie) {
            Some(session) => Ok(session),
            None => Err(WebError::Login(parse::login_problem(&response.text().await.unwrap_or_default()))),
        }
    }

    async fn page(&self, session: &Session, path: &str) -> Result<String, WebError> {
        let url = format!("{HN_WEB}/{path}");
        let response = self.http.get(url).header(COOKIE, format!("user={}", session.cookie)).send().await?;
        let html = response.error_for_status()?.text().await?;
        if parse::signed_in_user(&html).is_none() {
            return Err(WebError::SignedOut);
        }
        Ok(html)
    }

    /// Check the session still works; returns the signed-in name.
    pub async fn whoami(&self, session: &Session) -> Result<String, WebError> {
        self.online()?;
        let html = self.page(session, "news").await?;
        parse::signed_in_user(&html).ok_or(WebError::SignedOut)
    }

    /// Flip the upvote on `id`; returns whether it is now upvoted.
    pub async fn toggle_vote(&self, session: &Session, id: ItemId) -> Result<bool, WebError> {
        self.toggle_vote_on(session, id, id).await
    }

    /// Vote on `id` with the arrow found on `page`'s page: a poll option's
    /// arrow is on its poll's page, not its own.
    pub async fn toggle_vote_on(&self, session: &Session, id: ItemId, page: ItemId) -> Result<bool, WebError> {
        self.online()?;
        let html = self.page(session, &format!("item?id={page}")).await?;
        let (how, auth) = parse::vote_link(&html, id).ok_or(WebError::Unavailable("voting"))?;
        let url = format!("{HN_WEB}/vote?id={id}&how={}&auth={auth}&goto=item%3Fid%3D{page}", how.key());
        let response = self.http.get(url).header(COOKIE, format!("user={}", session.cookie)).send().await?;
        if !(response.status().is_redirection() || response.status().is_success()) {
            return Err(WebError::Rejected(response.status().to_string()));
        }
        Ok(how == VoteHow::Up)
    }

    /// Post `text` as a reply to `parent` (a story or a comment).
    pub async fn reply(&self, session: &Session, parent: ItemId, text: &str) -> Result<(), WebError> {
        self.online()?;
        let html = self.page(session, &format!("reply?id={parent}&goto=item%3Fid%3D{parent}")).await?;
        let hmac = parse::hmac(&html).ok_or(WebError::Unavailable("replies"))?;
        let goto = format!("item?id={parent}");
        let parent_id = parent.to_string();
        let form = [("parent", parent_id.as_str()), ("goto", goto.as_str()), ("hmac", hmac.as_str()), ("text", text)];
        let response = self.http.post(format!("{HN_WEB}/comment")).header(COOKIE, format!("user={}", session.cookie)).form(&form).send().await?;
        if response.status().is_redirection() && response.headers().contains_key(LOCATION) {
            return Ok(());
        }
        Err(WebError::Rejected(parse::notice(&response.text().await.unwrap_or_default())))
    }
}

#[cfg(test)]
mod tests {
    use super::Session;

    #[test]
    fn session_cookie_shape() {
        let session = Session::from_cookie("newt&s3cr3t").unwrap();
        assert_eq!(session.user(), "newt");
        assert!(Session::from_cookie("newt").is_none());
        assert!(Session::from_cookie("&x").is_none());
    }
}

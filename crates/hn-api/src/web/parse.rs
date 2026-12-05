//! Reading the few things the HN website exposes to signed-in users: vote
//! links with their auth token, the reply form's hmac, and error notices.

use std::sync::LazyLock;

use regex::Regex;

use crate::model::ItemId;

/// What clicking the arrow would do now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoteHow {
    Up,
    /// Already upvoted: the link takes the vote back.
    Un,
}

impl VoteHow {
    pub fn key(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Un => "un",
        }
    }
}

static VOTE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"vote\?id=(\d+)&(?:amp;)?how=(up|un)&(?:amp;)?auth=([0-9A-Za-z]+)"#).expect("valid regex"));
static HMAC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"name=["']hmac["']\s+value=["']([^"']+)["']"#).expect("valid regex"));
static ME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"id=["']me["']\s+href=["']user\?id=([^"'&]+)"#).expect("valid regex"));

/// The vote link for `id`: `Un` wins when present, since HN keeps the
/// hidden up-arrow link around after you vote.
pub fn vote_link(html: &str, id: ItemId) -> Option<(VoteHow, String)> {
    let mut found = None;
    for cap in VOTE.captures_iter(html) {
        if cap[1].parse::<ItemId>().ok() != Some(id) {
            continue;
        }
        let how = if &cap[2] == "un" { VoteHow::Un } else { VoteHow::Up };
        if found.is_none() || how == VoteHow::Un {
            found = Some((how, cap[3].to_string()));
        }
    }
    found
}

pub fn hmac(html: &str) -> Option<String> {
    HMAC.captures(html).map(|cap| cap[1].to_string())
}

/// The signed-in user named in the page header, if any.
pub fn signed_in_user(html: &str) -> Option<String> {
    ME.captures(html).map(|cap| cap[1].to_string())
}

/// HN answers bad requests with a short plain page; keep its first line.
pub fn notice(html: &str) -> String {
    let text = html_escape::decode_html_entities(html);
    let plain = Regex::new(r"<[^>]+>").expect("valid regex").replace_all(&text, " ").into_owned();
    let line = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    line.chars().take(160).collect()
}

/// The login page came back instead of a redirect: why?
pub fn login_problem(html: &str) -> &'static str {
    if html.contains("recaptcha") || html.contains("Validation required") {
        "Hacker News wants a captcha for this login; sign in once on the website, then try again."
    } else {
        "Bad login: check the username and password."
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ITEM: &str = r#"<a id='up_42' class='clicky nosee' href='vote?id=42&amp;how=up&amp;auth=abc123&amp;goto=item%3Fid%3D42'></a>
        <a id='up_7' href='vote?id=7&amp;how=up&amp;auth=zzz&amp;goto=item%3Fid%3D42'></a>
        <a id='un_42' class='clicky' href='vote?id=42&amp;how=un&amp;auth=abc123&amp;goto=item%3Fid%3D42'>unvote</a>
        <a id="me" href="user?id=newt">newt</a>
        <form action="comment" method="post"><input type="hidden" name="parent" value="42"><input type="hidden" name="hmac" value="f00d"></form>"#;

    #[test]
    fn finds_vote_state_and_token() {
        assert_eq!(vote_link(ITEM, 42), Some((VoteHow::Un, "abc123".into())));
        assert_eq!(vote_link(ITEM, 7), Some((VoteHow::Up, "zzz".into())));
        assert_eq!(vote_link(ITEM, 9), None);
    }

    #[test]
    fn finds_form_fields_and_user() {
        assert_eq!(hmac(ITEM).as_deref(), Some("f00d"));
        assert_eq!(signed_in_user(ITEM).as_deref(), Some("newt"));
        assert_eq!(notice("<html><body>You&#x27;re posting   too fast.</body></html>"), "You're posting too fast.");
    }
}

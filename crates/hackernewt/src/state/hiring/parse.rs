//! Reading a "Who is hiring?" comment. By convention its first line is
//! `Company | Role | Location | REMOTE | VISA | ...`; the rest describes the
//! job. Flags come from that line, with a few common phrases in the body.

use hn_api::ItemId;

use crate::util::html;

/// One job posting: a top-level comment in the month's thread.
#[derive(Debug, Clone, PartialEq)]
pub struct Posting {
    pub id: ItemId,
    pub by: String,
    pub time: i64,
    pub company: String,
    /// The rest of the first line, split at `|`: role, place, pay...
    pub fields: Vec<String>,
    /// The whole comment, as HN sent it.
    pub html: String,
    /// Everything, lowercased, for the filter box.
    pub hay: String,
    pub remote: bool,
    pub onsite: bool,
    pub visa: bool,
}

/// `html`'s first paragraph, as text.
fn first_line(html: &str) -> String {
    let head = html.split("<p>").next().unwrap_or_default();
    html::plain(head).lines().next().unwrap_or_default().trim().to_string()
}

fn any(text: &str, words: &[&str]) -> bool {
    words.iter().any(|w| text.contains(w))
}

pub fn posting(id: ItemId, by: &str, time: i64, html: &str) -> Option<Posting> {
    let line = first_line(html);
    if line.is_empty() {
        return None;
    }
    let mut parts = line.split('|').map(str::trim).filter(|s| !s.is_empty()).map(String::from);
    let company = parts.next()?;
    let fields: Vec<String> = parts.collect();
    let head = line.to_lowercase();
    let body = html::plain(html).to_lowercase();
    let remote = (head.contains("remote") && !any(&head, &["no remote", "not remote", "remote: no"])) || any(&body, &["fully remote", "remote-first", "remote first"]);
    let onsite = any(&head, &["onsite", "on-site", "on site", "in office", "in-office", "hybrid"]);
    let visa = (head.contains("visa") && !any(&head, &["no visa", "visa: no"])) || any(&body, &["visa sponsorship available", "we sponsor visas", "sponsor visas"]);
    let hay = format!("{company} {line} {body} {by}").to_lowercase();
    Some(Posting { id, by: by.to_string(), time, company, fields, html: html.to_string(), hay, remote, onsite, visa })
}

#[cfg(test)]
mod tests {
    use super::posting;

    #[test]
    fn reads_the_first_line() {
        let p = posting(1, "ann", 0, "Lumenkit | Rust Engineer | Berlin | REMOTE | VISA<p>We build things.").unwrap();
        assert_eq!(p.company, "Lumenkit");
        assert_eq!(p.fields, ["Rust Engineer", "Berlin", "REMOTE", "VISA"]);
        assert!(p.remote && p.visa && !p.onsite);
    }

    #[test]
    fn reads_what_is_ruled_out() {
        let p = posting(1, "ann", 0, "Orchardly | Designer | NYC (Onsite) | No remote | No visa<p>Hi").unwrap();
        assert!(!p.remote && !p.visa && p.onsite);
        let p = posting(1, "ann", 0, "Kelp | Engineer | London<p>We are fully remote and offer visa sponsorship available to all.").unwrap();
        assert!(p.remote && p.visa);
        assert!(posting(1, "ann", 0, "").is_none());
    }
}

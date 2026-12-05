//! # hn-jobs
//!
//! Turns a free-form Hacker News job title such as
//! `"Jiga (YC W21) Is Hiring Staff Product Manager to Make Manufacturing Great Again"`
//! into a [`JobPosting`] with company, YC cohort, roles, seniority,
//! category, work mode, location and tagline — and from that, tags.
//!
//! ## Algorithm
//! 1. **Normalize** – decode entities, collapse whitespace ([`text`]).
//! 2. **Cohort** – find a YC batch like `(YC W21)`, `(S19)` or `YC X25`;
//!    the text before it is the company ([`cohort`]).
//! 3. **Hiring clause** – strip the verb (`is hiring`, `seeks`, …) and
//!    articles; the role phrase runs up to the first boundary word
//!    (`to`, `who`, `in`, dashes, punctuation) ([`role`]).
//! 4. **Roles** – split coordinated roles (`engineers and designers`).
//! 5. **Classify** – seniority, category, remote/hybrid/on-site and
//!    location from keyword tables ([`classify`]).
//! 6. **Tagline** – whatever follows the role, minus its connector.

mod classify;
mod cohort;
mod company;
mod model;
mod role;
mod text;

pub use classify::{Category, Seniority, WorkMode};
pub use cohort::{Cohort, Season};
pub use model::{JobPosting, JobTag, TagKind};

/// Parse a job title. Never fails: unknown parts are left empty.
pub fn parse_title(title: &str) -> JobPosting {
    let raw = text::normalize(title);
    let found = cohort::find(&raw);

    let (company, rest) = match &found {
        Some(hit) => split_around_cohort(&raw, hit.start, hit.end),
        None => company::split_company(&raw),
    };
    let clause = role::parse_clause(&rest);
    let roles = clause.roles;
    let lead_role = roles.first().map(String::as_str).unwrap_or_default();

    JobPosting {
        company: company.or(clause.company),
        cohort: found.map(|hit| hit.cohort),
        seniority: classify::seniority(lead_role),
        category: classify::category(&roles.join(" ")),
        work_mode: classify::work_mode(&raw),
        location: clause.location.or_else(|| classify::location(&raw)),
        tagline: clause.tagline,
        roles,
        raw,
    }
}

/// Company before the cohort; for `Role at Company (YC S23)` the role part
/// is moved after the cohort so the clause parser sees it.
fn split_around_cohort(raw: &str, start: usize, end: usize) -> (Option<String>, String) {
    let before = text::trim_separators(&raw[..start]);
    let after = text::trim_separators(&raw[end..]);
    if let Some((role, company)) = text::rsplit_word(before, "at") {
        let rest = format!("hiring {role} {after}");
        return (Some(company.to_string()), rest);
    }
    let company = (!before.is_empty()).then(|| before.to_string());
    (company, after.to_string())
}

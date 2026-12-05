//! Keyword tables: seniority, category, work mode and location.

use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

const ROLE_WORDS: &[&str] = &[
    "engineer",
    "developer",
    "dev",
    "devs",
    "programmer",
    "scientist",
    "designer",
    "manager",
    "pm",
    "lead",
    "head",
    "director",
    "vp",
    "architect",
    "analyst",
    "researcher",
    "writer",
    "marketer",
    "recruiter",
    "intern",
    "executive",
    "representative",
    "rep",
    "specialist",
    "associate",
    "sre",
    "swe",
    "cto",
    "coo",
    "cfo",
    "founder",
    "generalist",
    "operator",
    "strategist",
    "consultant",
    "technician",
    "administrator",
    "admin",
    "accountant",
    "counsel",
    "advocate",
    "editor",
    "hacker",
    "chief",
    "officer",
    "coordinator",
    "machinist",
    "mechanic",
    "partner",
    "builder",
    "tinkerer",
    "producer",
    "artist",
    "physicist",
    "chemist",
    "biologist",
    "contractor",
    "freelancer",
    "contributor",
    "fellow",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Seniority {
    Intern,
    Junior,
    Senior,
    Staff,
    Principal,
    Lead,
    Founding,
    Head,
    Executive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Category {
    Engineering,
    Data,
    Product,
    Design,
    Sales,
    Marketing,
    Operations,
    Research,
    Support,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WorkMode {
    Remote,
    Hybrid,
    OnSite,
}

static WORK_MODE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(?:fully\s+)?(?:remote(?:[- ]first|[- ]friendly|[- ]ok)?|hybrid|on[- ]?site|in[- ]office|in[- ]person)\b").unwrap());
static IN_PLACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b[Ii]n\s+((?:NYC|SF|[A-Z][a-z]+(?:\s+[A-Z][a-z]+)?)(?:,\s*[A-Z]{2})?)\b").unwrap());

fn words(s: &str) -> impl Iterator<Item = String> + '_ {
    s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_ascii_lowercase)
}

/// Does the phrase name a role ("engineers", "Head of Design", "SRE")?
pub fn has_role_word(phrase: &str) -> bool {
    words(phrase).any(|w| {
        let singular = w.strip_suffix('s').unwrap_or(&w);
        ROLE_WORDS.contains(&w.as_str()) || ROLE_WORDS.contains(&singular)
    })
}

/// Remove remote/hybrid/on-site words from a phrase.
pub fn strip_work_mode(phrase: &str) -> String {
    let stripped = WORK_MODE.replace_all(phrase, "");
    stripped.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn seniority(role: &str) -> Option<Seniority> {
    let has = |list: &[&str]| words(role).any(|w| list.contains(&w.as_str()));
    let lower = role.to_ascii_lowercase();
    Some(if has(&["intern", "interns", "internship"]) {
        Seniority::Intern
    } else if has(&["junior", "jr", "graduate", "entry"]) {
        Seniority::Junior
    } else if has(&["founding", "first"]) {
        Seniority::Founding
    } else if has(&["vp", "cto", "coo", "cfo", "chief", "director"]) {
        Seniority::Executive
    } else if lower.starts_with("head of") || has(&["head"]) {
        Seniority::Head
    } else if has(&["principal", "distinguished"]) {
        Seniority::Principal
    } else if has(&["staff"]) {
        Seniority::Staff
    } else if has(&["lead", "leads"]) {
        Seniority::Lead
    } else if has(&["senior", "sr"]) {
        Seniority::Senior
    } else {
        return None;
    })
}

pub fn category(roles: &str) -> Option<Category> {
    let lower = roles.to_ascii_lowercase();
    let any = |keys: &[&str]| keys.iter().any(|k| lower.contains(k));
    Some(if any(&["product manager", "product lead", "head of product", " pm", "pm "]) || lower == "pm" {
        Category::Product
    } else if any(&["design", "ux", "ui "]) {
        Category::Design
    } else if any(&["data ", "analytics", "analyst", "machine learning", "ml "]) {
        Category::Data
    } else if any(&["research", "scientist", "physicist", "chemist", "biologist"]) {
        Category::Research
    } else if any(&["engineer", "developer", "dev", "programmer", "sre", "swe", "architect", "hacker", "cto"]) {
        Category::Engineering
    } else if any(&["sales", "account exec", "business development", "bdr", "sdr", "gtm"]) {
        Category::Sales
    } else if any(&["marketing", "marketer", "growth", "content", "writer", "brand"]) {
        Category::Marketing
    } else if any(&["support", "success", "solutions"]) {
        Category::Support
    } else if any(&["operations", "ops", "recruit", "finance", "accountant", "counsel", "chief of staff"]) {
        Category::Operations
    } else {
        return None;
    })
}

pub fn work_mode(title: &str) -> Option<WorkMode> {
    let m = WORK_MODE.find(title)?.as_str().to_ascii_lowercase();
    Some(if m.contains("remote") {
        WorkMode::Remote
    } else if m.contains("hybrid") {
        WorkMode::Hybrid
    } else {
        WorkMode::OnSite
    })
}

/// Fallback location: `in Berlin`, `in NYC`, `in Austin, TX`.
pub fn location(title: &str) -> Option<String> {
    IN_PLACE.captures(title).map(|c| c[1].to_string())
}

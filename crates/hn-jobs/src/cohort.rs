//! Y Combinator batch detection: `(YC W21)`, `(S19)`, `YC X25`, `(YC Fall 2024)`.

use std::fmt;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Season {
    Winter,
    Spring,
    Summer,
    Fall,
    /// A batch letter this parser does not know yet (e.g. `P26`).
    Other(char),
}

impl Season {
    fn from_token(token: &str) -> Option<Self> {
        match token.to_ascii_lowercase().as_str() {
            "w" | "winter" => Some(Self::Winter),
            "x" | "spring" => Some(Self::Spring), // YC labels spring batches "X"
            "s" | "summer" => Some(Self::Summer),
            "f" | "fall" => Some(Self::Fall),
            t if t.len() == 1 => t.chars().next().map(|c| Self::Other(c.to_ascii_uppercase())),
            _ => None,
        }
    }

    pub fn letter(self) -> char {
        match self {
            Self::Winter => 'W',
            Self::Spring => 'X',
            Self::Summer => 'S',
            Self::Fall => 'F',
            Self::Other(c) => c,
        }
    }
}

/// A YC batch such as Winter 2021.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Cohort {
    pub season: Season,
    pub year: u16,
}

impl Cohort {
    /// `W21` style code.
    pub fn code(&self) -> String {
        format!("{}{:02}", self.season.letter(), self.year % 100)
    }
}

impl fmt::Display for Cohort {
    /// `Winter '21` style label.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let yy = self.year % 100;
        match self.season {
            Season::Other(_) => write!(f, "Batch {}", self.code()),
            season => write!(f, "{season:?} '{yy:02}"),
        }
    }
}

/// A cohort plus the byte span it occupied in the title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CohortHit {
    pub cohort: Cohort,
    pub start: usize,
    pub end: usize,
}

/// `(YC W21)`, `(YC P26)`: any batch letter after an explicit "YC".
static PAREN_YC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\(\s*YC\s*[-:]?\s*([A-Z]|winter|summer|fall|spring)\s*'?\s*(\d{2}|\d{4})\s*\)").unwrap());
/// `(W21)`: only well-known letters without "YC".
static PAREN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\(\s*(W|S|F|X|winter|summer|fall|spring)\s*'?\s*(\d{2}|\d{4})\s*\)").unwrap());
/// `YC S19` without parentheses.
static BARE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bYC\s+([A-Z]|winter|summer|fall|spring)\s*'?(\d{2}|\d{4})\b").unwrap());

/// Find the first YC batch mention.
pub fn find(title: &str) -> Option<CohortHit> {
    let caps = PAREN_YC.captures(title).or_else(|| PAREN.captures(title)).or_else(|| BARE.captures(title))?;
    let whole = caps.get(0)?;
    let season = Season::from_token(&caps[1])?;
    let year: u16 = caps[2].parse().ok()?;
    let year = if year < 100 { 2000 + year } else { year };
    Some(CohortHit { cohort: Cohort { season, year }, start: whole.start(), end: whole.end() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_variants() {
        let hit = find("Jiga (YC W21) Is Hiring").unwrap();
        assert_eq!(hit.cohort.to_string(), "Winter '21");
        assert_eq!(hit.cohort.code(), "W21");
        assert_eq!(find("Ivy (X25) hiring").unwrap().cohort.season, Season::Spring);
        assert_eq!(find("Foo (YC Fall 2024)").unwrap().cohort.year, 2024);
        assert_eq!(find("Bar, YC S19, hiring").unwrap().cohort.season, Season::Summer);
        assert_eq!(find("Autostep (YC P26)").unwrap().cohort.to_string(), "Batch P26");
        assert!(find("Gumroad is hiring").is_none());
        assert!(find("Engineer (Remote)").is_none());
    }
}

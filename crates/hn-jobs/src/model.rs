//! Parsed job posting and its tags.

use serde::{Deserialize, Serialize};

use crate::classify::{Category, Seniority, WorkMode};
use crate::cohort::Cohort;

/// A job title broken into its parts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct JobPosting {
    /// Normalized original title.
    pub raw: String,
    pub company: Option<String>,
    pub cohort: Option<Cohort>,
    /// One or more roles, title-cased ("Staff Product Manager").
    pub roles: Vec<String>,
    pub seniority: Option<Seniority>,
    pub category: Option<Category>,
    pub work_mode: Option<WorkMode>,
    pub location: Option<String>,
    /// Pitch after the role ("Make Manufacturing Great Again").
    pub tagline: Option<String>,
}

/// What a tag describes; the UI colours tags by kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TagKind {
    YCombinator,
    Cohort,
    Company,
    Role,
    Seniority,
    Category,
    WorkMode,
    Location,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct JobTag {
    pub kind: TagKind,
    pub label: String,
}

impl JobPosting {
    pub fn is_yc(&self) -> bool {
        self.cohort.is_some()
    }

    /// Ordered tags: YC, cohort, company, roles, then descriptors.
    pub fn tags(&self) -> Vec<JobTag> {
        let mut tags = Vec::new();
        let mut push = |kind, label: String| tags.push(JobTag { kind, label });
        if let Some(cohort) = self.cohort {
            push(TagKind::YCombinator, "YC".into());
            push(TagKind::Cohort, cohort.to_string());
        }
        if let Some(company) = &self.company {
            push(TagKind::Company, company.clone());
        }
        for role in &self.roles {
            push(TagKind::Role, role.clone());
        }
        if let Some(s) = self.seniority {
            push(TagKind::Seniority, format!("{s:?}"));
        }
        if let Some(c) = self.category {
            push(TagKind::Category, format!("{c:?}"));
        }
        if let Some(m) = self.work_mode {
            let label = match m {
                WorkMode::Remote => "Remote",
                WorkMode::Hybrid => "Hybrid",
                WorkMode::OnSite => "On-site",
            };
            push(TagKind::WorkMode, label.into());
        }
        if let Some(l) = &self.location {
            push(TagKind::Location, l.clone());
        }
        tags
    }

    /// Lower-cased haystack used by the jobs search box.
    pub fn search_text(&self) -> String {
        let tags: Vec<String> = self.tags().into_iter().map(|t| t.label).collect();
        format!("{} {}", self.raw, tags.join(" ")).to_lowercase()
    }
}

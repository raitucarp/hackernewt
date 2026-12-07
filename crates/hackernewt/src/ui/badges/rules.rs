//! Which badges a profile earns. HN has no badges; these are HackerNewt's
//! own, worked out from four public facts: how long ago the account was
//! made, its karma, how much it has posted, and when it last posted.

use hn_api::User;

const DAY: i64 = 86_400;
const YEAR: i64 = 365 * DAY;

/// What a badge measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Tenure,
    Karma,
    Posts,
    Activity,
}

/// How rare a badge is: one to four, or a plain status (activity).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    Status,
    Bronze,
    Silver,
    Gold,
    Platinum,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Badge {
    pub family: Family,
    pub tier: Tier,
    pub name: &'static str,
    /// What earned it, for the tooltip.
    pub hint: &'static str,
}

type Ladder = [(i64, Tier, &'static str, &'static str)];

const TENURE: &Ladder = &[
    (15 * YEAR, Tier::Platinum, "Pioneer", "Member for 15 years or more"),
    (10 * YEAR, Tier::Gold, "Old guard", "Member for 10 years or more"),
    (5 * YEAR, Tier::Silver, "Veteran", "Member for 5 years or more"),
    (2 * YEAR, Tier::Bronze, "Regular", "Member for 2 years or more"),
];
const KARMA: &Ladder = &[
    (50_000, Tier::Platinum, "Luminary", "50,000 karma or more"),
    (10_000, Tier::Gold, "Notable", "10,000 karma or more"),
    (2_500, Tier::Silver, "Respected", "2,500 karma or more"),
    (500, Tier::Bronze, "Rising", "500 karma or more"),
];
const POSTS: &Ladder = &[
    (10_000, Tier::Platinum, "Archivist", "10,000 stories and comments or more"),
    (2_500, Tier::Gold, "Tireless", "2,500 stories and comments or more"),
    (500, Tier::Silver, "Prolific", "500 stories and comments or more"),
    (50, Tier::Bronze, "Contributor", "50 stories and comments or more"),
];

fn climb(family: Family, ladder: &Ladder, value: i64) -> Option<Badge> {
    ladder.iter().find(|(at, ..)| value >= *at).map(|&(_, tier, name, hint)| Badge { family, tier, name, hint })
}

/// The badges `user` has earned, rarest family first: tenure, karma,
/// posts, then activity once `last_active` (their newest post) is known.
pub fn earned(user: &User, last_active: Option<i64>, now: i64) -> Vec<Badge> {
    let age = now - user.created;
    let tenure = if user.created > 0 && age < YEAR {
        Some(Badge { family: Family::Tenure, tier: Tier::Status, name: "Newcomer", hint: "Joined less than a year ago" })
    } else {
        climb(Family::Tenure, TENURE, age)
    };
    let activity = last_active.and_then(|at| {
        let since = now - at;
        let (name, hint) = match since {
            s if s < 3600 => ("Active now", "Posted in the last hour"),
            s if s < DAY => ("Active today", "Posted in the last day"),
            s if s < 7 * DAY => ("Active this week", "Posted in the last week"),
            s if s > YEAR => ("Dormant", "Nothing posted for over a year"),
            _ => return None,
        };
        Some(Badge { family: Family::Activity, tier: Tier::Status, name, hint })
    });
    [tenure, climb(Family::Karma, KARMA, user.karma), climb(Family::Posts, POSTS, user.submitted.len() as i64), activity].into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(age_days: i64, karma: i64, posts: usize, now: i64) -> User {
        User { id: "x".into(), created: now - age_days * DAY, karma, about: None, submitted: vec![1; posts] }
    }

    #[test]
    fn ladders_pick_the_highest_rung() {
        let now = 30 * YEAR;
        let names = |u: &User, active| earned(u, active, now).into_iter().map(|b| b.name).collect::<Vec<_>>();
        assert_eq!(names(&user(12 * 365, 12_044, 600, now), Some(now - 120)), ["Old guard", "Notable", "Prolific", "Active now"]);
        assert_eq!(names(&user(100, 40, 3, now), Some(now - 3 * DAY)), ["Newcomer", "Active this week"]);
        assert_eq!(names(&user(400, 499, 49, now), Some(now - 30 * DAY)), Vec::<&str>::new());
        assert_eq!(names(&user(16 * 365, 60_000, 12_000, now), Some(now - 2 * YEAR)), ["Pioneer", "Luminary", "Archivist", "Dormant"]);
        assert_eq!(earned(&user(3 * 365, 2_500, 0, now), None, now)[1].tier, Tier::Silver);
    }
}

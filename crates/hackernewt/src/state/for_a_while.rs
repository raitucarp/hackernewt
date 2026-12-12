//! Muted for a while: everything put away with an end, in one list, the
//! soonest back first: mutes for a week or until a time (sites, words,
//! people, a snoozed person among them, see `filters::expiry`) and snoozed
//! stories (see `snooze`). Waking one ends it now.

use gpui_kit::App;
use hn_api::ItemId;

use super::filters::{self, Kind, Which, expiry};
use super::{AppState, snooze};

/// What's away.
#[derive(Debug, Clone, PartialEq)]
pub enum Away {
    Rule(Kind, String),
    Story(ItemId),
}

/// Every timed mute and snoozed story with when it ends, soonest first.
pub fn list(cx: &App) -> Vec<(Away, i64)> {
    let now = hn_cache::now();
    let mut all: Vec<(Away, i64)> = expiry::timed(cx).into_iter().map(|(kind, value, until)| (Away::Rule(kind, value), until)).collect();
    all.extend(snooze::all(cx).into_iter().map(|(id, until)| (Away::Story(id), until)));
    all.retain(|(_, until)| *until > now);
    all.sort_by_key(|(_, until)| *until);
    all
}

/// How it's named in the list: `@name`, a site, “a word”, or the story's title.
pub fn name(away: &Away, cx: &App) -> String {
    match away {
        Away::Rule(Kind::Person, who) => format!("@{who}"),
        Away::Rule(Kind::Word, word) => format!("“{word}”"),
        Away::Rule(Kind::Site, site) => site.clone(),
        Away::Story(id) => AppState::items(cx).read(cx).get(*id).map_or_else(|| format!("Story {id}"), |i| i.title().to_string()),
    }
}

/// Bring it back now.
pub fn wake(away: &Away, cx: &mut App) {
    match away {
        Away::Rule(kind, value) => filters::remove(Which::Mute, *kind, value, cx),
        Away::Story(id) => snooze::wake(*id, cx),
    }
}

/// What's left until `until`: "back in 40 min", "back in 5 h", "back in 3 days".
pub fn left(until: i64, now: i64) -> String {
    let secs = (until - now).max(0);
    match secs {
        s if s < 3600 => format!("back in {} min", (s / 60).max(1)),
        s if s < 86_400 => format!("back in {} h", (s + 1800) / 3600),
        // Days round up, as the mute lists' "3 days left" does.
        s => match (s + 86_399) / 86_400 {
            1 => "back in a day".into(),
            n => format!("back in {n} days"),
        },
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn says_when_it_comes_back() {
        let left = |secs: i64| super::left(1000 + secs, 1000);
        assert_eq!(
            [left(30), left(45 * 60), left(5 * 3600 + 100), left(86_400), left(86_400 + 3600), left(3 * 86_400 - 60)],
            ["back in 1 min", "back in 45 min", "back in 5 h", "back in a day", "back in 2 days", "back in 3 days"]
        );
    }
}

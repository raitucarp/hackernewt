//! Revisit: one passage from your highlights, a week old or more, brought
//! back each day on the Highlights page, so what you kept gets read again.
//! The day picks it; Another steps to the next one for the session.

use gpui_kit::{App, Global};

use super::highlights::Highlight;

const DAY: i64 = 86_400;
/// How old a highlight must be to come back.
const AGE: i64 = 7 * DAY;

#[derive(Default)]
struct Skip(usize);

impl Global for Skip {}

/// Which of `all` comes back on the day of `now`, `skip` steps on.
pub fn pick(all: &[Highlight], now: i64, skip: usize) -> Option<usize> {
    let old: Vec<usize> = all.iter().enumerate().filter(|(_, h)| now - h.added >= AGE).map(|(ix, _)| ix).collect();
    if old.is_empty() {
        return None;
    }
    // Days mixed so neighbouring days don't land on neighbouring passages.
    let day = (now / DAY) as usize;
    old.get((day.wrapping_mul(7919) + skip) % old.len()).copied()
}

/// Today's passage of `all`, as far on as Another has stepped.
pub fn today(all: &[Highlight], cx: &App) -> Option<usize> {
    pick(all, hn_cache::now(), cx.try_global::<Skip>().map_or(0, |s| s.0))
}

/// Step to another passage.
pub fn another(cx: &mut App) {
    cx.default_global::<Skip>().0 += 1;
    cx.refresh_windows();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kept(id: u64, days_ago: i64, now: i64) -> Highlight {
        Highlight { id, item: 1, by: "a".into(), title: "t".into(), quote: "q".into(), note: String::new(), added: now - days_ago * DAY, article: false, tags: Vec::new() }
    }

    #[test]
    fn brings_back_only_older_passages_and_steps_through_them() {
        let now = 1_796_904_000;
        let all = [kept(1, 1, now), kept(2, 10, now), kept(3, 30, now)];
        let first = pick(&all, now, 0).unwrap();
        assert!(first == 1 || first == 2);
        assert_ne!(pick(&all, now, 1), Some(first));
        assert_eq!(pick(&all, now, 2), Some(first));
        assert_eq!(pick(&all[..1], now, 0), None);
    }
}

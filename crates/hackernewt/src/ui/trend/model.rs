//! A story's growth as two lines (points, comments) over time, read from
//! its score history. A story starts with 1 point and no comments, so the
//! line begins at the moment it was posted; until HackerNewt first saw it,
//! that stretch is a straight guess and is drawn as one.

use hn_api::Item;
use hn_cache::{Sample, history};

/// One line: `(unix seconds, value)`, oldest first.
#[derive(Debug, Clone, PartialEq)]
pub struct Series(pub Vec<(i64, f32)>);

impl Series {
    /// The value at `at`, read off the line (flat before and after it).
    pub fn at(&self, at: i64) -> f32 {
        let pts = &self.0;
        let Some(&(first_at, first)) = pts.first() else { return 0. };
        if at <= first_at {
            return first;
        }
        for pair in pts.windows(2) {
            let ((t0, v0), (t1, v1)) = (pair[0], pair[1]);
            if at <= t1 {
                let span = (t1 - t0).max(1) as f32;
                return v0 + (v1 - v0) * (at - t0) as f32 / span;
            }
        }
        pts.last().map_or(0., |p| p.1)
    }

    pub fn last(&self) -> f32 {
        self.0.last().map_or(0., |p| p.1)
    }

    pub fn peak(&self) -> f32 {
        self.0.iter().map(|p| p.1).fold(0., f32::max)
    }

    /// How much it rose over the `secs` before `now`.
    pub fn gain(&self, secs: i64, now: i64) -> i64 {
        (self.at(now) - self.at(now - secs)).round() as i64
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Trend {
    pub points: Series,
    pub comments: Series,
    /// When the story was posted.
    pub start: i64,
    /// When HackerNewt first saw it; the line before this is a guess.
    pub first_seen: i64,
    /// When it was last seen.
    pub end: i64,
    /// Real samples behind the line.
    pub samples: usize,
}

impl Trend {
    /// `None` for comments, jobs and stories never seen fresh.
    pub fn of(item: &Item, samples: &[Sample]) -> Option<Self> {
        if !history::tracked(item) {
            return None;
        }
        let first = samples.first()?;
        let mut points = Vec::with_capacity(samples.len() + 1);
        let mut comments = Vec::with_capacity(samples.len() + 1);
        if item.time > 0 && item.time < first.at {
            points.push((item.time, 1.));
            comments.push((item.time, 0.));
        }
        for s in samples {
            points.push((s.at, s.score as f32));
            comments.push((s.at, s.comments as f32));
        }
        let start = points[0].0;
        let end = samples.last().map_or(first.at, |s| s.at);
        Some(Self { points: Series(points), comments: Series(comments), start, first_seen: first.at, end, samples: samples.len() })
    }

    /// Whether there is a line worth drawing (more than a single moment).
    pub fn drawable(&self) -> bool {
        self.end > self.start && self.points.0.len() > 1
    }

    /// Points gained over the `secs` before `now`, when that stretch is
    /// known: the story went up within it (it started at 1 point), or
    /// HackerNewt had seen it by its start. `None` while the only line over
    /// that stretch is the guess before the story was first seen.
    pub fn rise(&self, secs: i64, now: i64) -> Option<i64> {
        let from = now - secs;
        (self.start >= from || self.first_seen <= from).then(|| self.points.gain(secs, now))
    }

    /// The part before HackerNewt saw the story, as a share of the width.
    pub fn guessed_share(&self) -> f32 {
        let span = (self.end - self.start).max(1) as f32;
        ((self.first_seen - self.start) as f32 / span).clamp(0., 1.)
    }
}

/// Text for a change: `+48`, `−3` or `no change`.
pub fn signed(n: i64) -> String {
    match n {
        0 => "no change".into(),
        n if n > 0 => format!("+{}", crate::util::format::compact(n)),
        n => format!("−{}", crate::util::format::compact(-n)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hn_api::ItemKind;

    fn story(time: i64) -> Item {
        Item { id: 1, kind: ItemKind::Story, time, score: 40, descendants: 10, ..Default::default() }
    }

    fn s(at: i64, score: i64, comments: i64) -> Sample {
        Sample { at, score, comments }
    }

    #[test]
    fn starts_at_the_post_with_one_point() {
        let t = Trend::of(&story(1000), &[s(4600, 30, 6), s(8200, 40, 10)]).unwrap();
        assert_eq!(t.points.0[0], (1000, 1.));
        assert_eq!(t.comments.0[0], (1000, 0.));
        assert_eq!((t.start, t.first_seen, t.end, t.samples), (1000, 4600, 8200, 2));
        assert!(t.drawable());
        assert!((t.guessed_share() - 0.5).abs() < 0.01);
    }

    #[test]
    fn reads_values_and_gains_off_the_line() {
        let t = Trend::of(&story(0), &[s(3600, 101, 0), s(7200, 201, 50)]).unwrap();
        // Posted at 0 (unknown time): no guessed start, flat before the first sample.
        assert_eq!(t.points.at(1800), 101.);
        assert_eq!(t.points.at(5400), 151.);
        assert_eq!(t.points.at(99_999), 201.);
        assert_eq!(t.points.gain(3600, 7200), 100);
        assert_eq!(t.comments.gain(1800, 7200), 25);
        assert_eq!(t.points.peak(), 201.);
    }

    #[test]
    fn rises_only_over_known_stretches() {
        // Posted within the hour: from 1 point at the post, exactly.
        let young = Trend::of(&story(9000), &[s(10_000, 41, 3)]).unwrap();
        assert_eq!(young.rise(3600, 10_800), Some(40));
        // Seen for over an hour: read off the observed line.
        let watched = Trend::of(&story(0), &[s(3600, 100, 0), s(7200, 160, 0)]).unwrap();
        assert_eq!(watched.rise(3600, 7200), Some(60));
        // Posted hours ago, first seen ten minutes ago: only a guess.
        let late = Trend::of(&story(1000), &[s(20_000, 300, 9)]).unwrap();
        assert_eq!(late.rise(3600, 20_600), None);
    }

    #[test]
    fn only_stories_with_samples() {
        assert!(Trend::of(&story(0), &[]).is_none());
        let comment = Item { kind: ItemKind::Comment, ..story(0) };
        assert!(Trend::of(&comment, &[s(10, 1, 0)]).is_none());
        let one = Trend::of(&story(50), &[s(50, 1, 0)]).unwrap();
        assert!(!one.drawable());
        assert_eq!(signed(-3), "−3");
        assert_eq!(signed(0), "no change");
    }
}

//! Made-up score history for the demo's stories, so the trend lines have
//! a shape on the first launch. Each story climbs from 1 point at its post
//! time to its fixture score just now, fast at first and then levelling
//! off, with the comments lagging a little behind. The same fixture always
//! gives the same curves.

use hn_api::{Item, ItemId};
use hn_cache::{Sample, history};

/// Small xorshift seeded from the story id.
struct Rng(u64);

impl Rng {
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % 10_000) as f32 / 10_000.
    }
}

/// History for every story in `items`, as seen at `now`.
pub fn curves(items: &[Item], now: i64) -> Vec<(ItemId, Vec<Sample>)> {
    items.iter().filter(|i| history::tracked(i) && i.time < now - 600).map(|i| (i.id, curve(i, now))).collect()
}

fn curve(item: &Item, now: i64) -> Vec<Sample> {
    let mut rng = Rng(item.id.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let end = now - 60;
    let age = (end - item.time).max(1) as f32;
    // Some stories were seen at once, others a while after they went up.
    let seen = if rng.unit() < 0.35 { 0. } else { 0.08 + rng.unit() * 0.22 };
    let steep = 1.4 + rng.unit() * 2.6;
    let rise = |u: f32| (1. - (-steep * u).exp()) / (1. - (-steep).exp());
    let count = (age / 900.).clamp(8., 40.) as usize;
    let mut out: Vec<Sample> = Vec::with_capacity(count);
    for step in 0..count {
        let base = seen + (1. - seen) * step as f32 / (count - 1) as f32;
        // Uneven gaps between updates, never past the end.
        let u = if step + 1 == count {
            1.
        } else {
            (base + (rng.unit() - 0.5) * 0.4 / count as f32).clamp(seen, 1.)
        };
        let at = item.time + (u * age) as i64;
        let score = 1 + ((item.score - 1).max(0) as f32 * rise(u)).round() as i64;
        let comments = (item.descendants as f32 * rise(u).powf(1.3)).round() as i64;
        let sample = Sample { at, score, comments };
        match out.last() {
            Some(last) if at <= last.at || (score, comments) == (last.score, last.comments) => {}
            Some(last) => out.push(Sample { score: score.max(last.score), comments: comments.max(last.comments), ..sample }),
            None => out.push(sample),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use hn_api::ItemKind;

    #[test]
    fn climbs_to_the_fixture_numbers() {
        let now = 100_000;
        let story = Item { id: 47_100_001, kind: ItemKind::Story, time: now - 6 * 3600, score: 742, descendants: 180, ..Default::default() };
        let comment = Item { id: 2, kind: ItemKind::Comment, time: now - 3600, ..Default::default() };
        let all = curves(&[story, comment], now);
        assert_eq!(all.len(), 1);
        let h = &all[0].1;
        assert!(h.len() >= 8);
        assert_eq!((h.last().unwrap().score, h.last().unwrap().comments), (742, 180));
        assert!(h.windows(2).all(|w| w[0].at < w[1].at && w[0].score <= w[1].score && w[0].comments <= w[1].comments));
        assert_eq!(curves(&[], now), Vec::new());
    }
}

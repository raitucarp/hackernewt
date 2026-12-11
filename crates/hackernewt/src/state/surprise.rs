//! Surprise me: a good story you haven't read, picked at random from the
//! stories loaded so far. Good means among the sixty with the most points,
//! and at least fifty of them; muted stories and jobs never come up.

use std::hash::BuildHasher as _;

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Window};
use hn_api::{ItemId, ItemKind};

use super::{AppState, Route, filters, reading};

/// The fewest points a surprise needs.
const MIN_POINTS: i64 = 50;
/// How many of the best stories the pick is made from.
const POOL: usize = 60;

/// One of the `POOL` stories with the most points, chosen by `seed`.
pub fn choose(mut stories: Vec<(ItemId, i64)>, seed: u64) -> Option<ItemId> {
    stories.retain(|(_, points)| *points >= MIN_POINTS);
    stories.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    stories.truncate(POOL);
    let at = usize::try_from(seed % stories.len().max(1) as u64).unwrap_or(0);
    stories.get(at).map(|(id, _)| *id)
}

/// Every loaded story you haven't read that could be a surprise.
fn candidates(cx: &App) -> Vec<(ItemId, i64)> {
    AppState::items(cx)
        .read(cx)
        .stories()
        .filter(|s| s.kind == ItemKind::Story && s.is_visible() && filters::shows(s, cx) && reading::mark(s.id, cx).is_none())
        .map(|s| (s.id, s.score))
        .collect()
}

/// Open a surprise, or say there's nothing left to suggest.
pub fn go(window: &mut Window, cx: &mut App) {
    let seed = std::collections::hash_map::RandomState::new().hash_one(hn_cache::now());
    match choose(candidates(cx), seed) {
        Some(id) => AppState::go(Route::Item(id), cx),
        None => window.push_notification("Nothing left to suggest: you've read every good story loaded. Open a feed to load more.", cx),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_among_the_best_only() {
        let stories = vec![(1, 10), (2, 500), (3, 80), (4, 49)];
        let picks: Vec<_> = (0..6).filter_map(|seed| choose(stories.clone(), seed)).collect();
        assert_eq!(picks, [2, 3, 2, 3, 2, 3]);
        assert_eq!(choose(vec![(1, 10)], 7), None);
        assert_eq!(choose(Vec::new(), 7), None);
    }

    #[test]
    fn the_pool_is_the_sixty_best() {
        let stories: Vec<_> = (0..100).map(|id| (id, 100 + id as i64)).collect();
        let worst = (0..200).filter_map(|seed| choose(stories.clone(), seed)).min();
        assert_eq!(worst, Some(40));
    }
}

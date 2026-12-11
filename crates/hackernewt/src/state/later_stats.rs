//! Read later at a glance, for History: how many stories wait, how many of
//! the queue you've read, what came in this week, how long the oldest has
//! waited, how long a story waits on average before you open it, and how
//! many are due by their read-by date.

use gpui_kit::App;

use super::{collections, read_by, read_later, reading};

const DAY: i64 = 86_400;

/// One queued story: when it was added, when you opened it, when it's due.
#[derive(Clone, Copy, Debug)]
pub struct Queued {
    pub added: i64,
    pub read: Option<i64>,
    pub by: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LaterStats {
    pub waiting: usize,
    pub read: usize,
    pub added_week: usize,
    /// Days the oldest unread story has waited.
    pub oldest: Option<i64>,
    /// Days between queueing and opening, over the stories read.
    pub wait: Option<f64>,
    /// Unread stories whose read-by date has come.
    pub due: usize,
}

impl LaterStats {
    pub fn is_empty(&self) -> bool {
        self.waiting + self.read == 0
    }
}

/// The figures for `queue` at `now`.
pub fn of(queue: &[Queued], now: i64) -> LaterStats {
    let unread: Vec<&Queued> = queue.iter().filter(|q| q.read.is_none()).collect();
    let waits: Vec<i64> = queue.iter().filter_map(|q| q.read.map(|at| (at - q.added).max(0))).collect();
    LaterStats {
        waiting: unread.len(),
        read: waits.len(),
        added_week: queue.iter().filter(|q| now - q.added < 7 * DAY).count(),
        oldest: unread.iter().map(|q| (now - q.added).max(0) / DAY).max(),
        wait: (!waits.is_empty()).then(|| waits.iter().sum::<i64>() as f64 / waits.len() as f64 / DAY as f64),
        due: unread.iter().filter(|q| q.by.is_some_and(|by| by <= now)).count(),
    }
}

/// The figures for the Read later queue as it stands.
pub fn now(cx: &App) -> LaterStats {
    let Some(queue) = collections::library(cx).get(read_later::ID) else { return LaterStats::default() };
    let queue: Vec<Queued> = queue.items.iter().map(|b| Queued { added: b.added, read: reading::mark(b.id, cx).map(|m| m.at), by: read_by::get(b.id, cx) }).collect();
    of(&queue, hn_cache::now())
}

/// "2 days", "under a day".
pub fn days(n: f64) -> String {
    match n {
        n if n < 1. => "under a day".into(),
        n if n < 1.5 => "1 day".into(),
        n => format!("{} days", n.round() as i64),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_796_904_000;

    #[test]
    fn counts_waiting_read_and_due() {
        let q = |days_ago: i64, read_after: Option<i64>, due_in: Option<i64>| Queued {
            added: NOW - days_ago * DAY,
            read: read_after.map(|d| NOW - days_ago * DAY + d * DAY),
            by: due_in.map(|d| NOW + d * DAY),
        };
        let stats = of(&[q(10, None, Some(-1)), q(3, Some(1), None), q(2, None, Some(2)), q(1, Some(0), None)], NOW);
        assert_eq!((stats.waiting, stats.read, stats.added_week, stats.oldest, stats.due), (2, 2, 3, Some(10), 1));
        assert_eq!(stats.wait, Some(0.5));
        assert_eq!(days(0.5), "under a day");
        assert_eq!(days(3.4), "3 days");
        assert!(of(&[], NOW).is_empty());
    }
}

//! Replies to a user, for the app's inbox. Hacker News sends no
//! notifications, so this reads public data: the user's newest posts
//! (`submitted`) and each post's direct replies (`kids`).

use std::cmp::Reverse;
use std::collections::HashSet;
use std::future::Future;

use hn_api::{Item, ItemId};

use crate::hub::Hub;

/// Newest posts watched for replies.
pub const WATCHED: usize = 30;
/// Most replies kept, newest first.
pub const KEPT: usize = 100;
/// Most replies fetched in one check; the rest wait for the next one.
const FETCH: usize = 200;
/// Hacker News stops taking comments on a post after two weeks, so older
/// posts are read from the cache instead of the network.
const OPEN_SECS: i64 = 14 * 24 * 3600;

/// What one check found.
#[derive(Debug, Clone, Default)]
pub struct Replies {
    /// The user's posts that were looked at, newest first.
    pub posts: Vec<Item>,
    /// Visible direct replies by other people, newest first.
    pub replies: Vec<Item>,
}

impl Hub {
    /// Direct replies to `name`'s newest posts. `None` when the user cannot
    /// be fetched (offline, unknown name); the reason is logged.
    pub fn replies_to(&self, name: String) -> impl Future<Output = Option<Replies>> + use<> {
        let (api, store) = (self.api.clone(), self.store.clone());
        let task = self.spawn(async move {
            let user = api.user(&name).await.inspect_err(|err| log::warn!("inbox: cannot fetch {name}: {err}")).ok()?;
            let _ = store.put_user(&user);
            let ids: Vec<ItemId> = user.submitted.iter().take(WATCHED).copied().collect();
            let now = hn_cache::now();
            let closed: Vec<Item> = store.items(&ids).into_iter().filter(|post| now - post.time > OPEN_SECS).collect();
            let open: Vec<ItemId> = ids.iter().copied().filter(|id| !closed.iter().any(|post| post.id == *id)).collect();
            let fresh = api.items(&open).await;
            let _ = store.put_items(&fresh);
            let mut posts: Vec<Item> = closed.into_iter().chain(fresh).collect();
            posts.sort_by_key(|post| Reverse(post.time));
            // A reply rarely changes once written: fetch only new ones.
            let kids: Vec<ItemId> = posts.iter().flat_map(|post| post.kids.iter().copied()).collect();
            let known = store.items(&kids);
            let missing = unknown(&kids, &known);
            let new = api.items(&missing).await;
            let _ = store.put_items(&new);
            Some(Replies { replies: pick(&name, known.into_iter().chain(new).collect()), posts })
        });
        async move { task.await.flatten() }
    }
}

/// Ids in `kids` not among `known`, newest (highest) first, at most [`FETCH`].
fn unknown(kids: &[ItemId], known: &[Item]) -> Vec<ItemId> {
    let known: HashSet<ItemId> = known.iter().map(|item| item.id).collect();
    let mut missing: Vec<ItemId> = kids.iter().copied().filter(|id| !known.contains(id)).collect();
    missing.sort_unstable_by_key(|id| Reverse(*id));
    missing.dedup();
    missing.truncate(FETCH);
    missing
}

/// Visible replies by someone other than `name`, newest first, at most [`KEPT`].
fn pick(name: &str, mut replies: Vec<Item>) -> Vec<Item> {
    replies.retain(|reply| reply.is_visible() && reply.by.as_deref() != Some(name));
    replies.sort_by_key(|reply| Reverse(reply.time));
    replies.dedup_by_key(|reply| reply.id);
    replies.truncate(KEPT);
    replies
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(id: ItemId, by: &str, time: i64) -> Item {
        Item { id, by: Some(by.into()), time, parent: Some(1), ..Item::default() }
    }

    #[test]
    fn keeps_other_peoples_visible_replies_newest_first() {
        let dead = Item { dead: true, ..reply(4, "bob", 40) };
        let deleted = Item { deleted: true, by: None, ..reply(5, "", 50) };
        let picked = pick("me", vec![reply(2, "ann", 20), reply(3, "me", 30), dead, deleted, reply(6, "cy", 60)]);
        assert_eq!(picked.iter().map(|r| r.id).collect::<Vec<_>>(), [6, 2]);
    }

    #[test]
    fn keeps_at_most_kept() {
        let many: Vec<Item> = (0..KEPT as u64 + 20).map(|id| reply(id, "ann", id as i64)).collect();
        let picked = pick("me", many);
        assert_eq!(picked.len(), KEPT);
        assert_eq!(picked[0].id, KEPT as u64 + 19);
    }

    #[test]
    fn fetches_only_unknown_replies_newest_first() {
        let known = vec![reply(3, "ann", 0)];
        assert_eq!(unknown(&[1, 3, 9, 5, 9], &known), [9, 5, 1]);
        let lots: Vec<ItemId> = (0..FETCH as u64 + 5).collect();
        assert_eq!(unknown(&lots, &[]).len(), FETCH);
    }
}

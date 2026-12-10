//! Users and their avatar files.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use gpui_kit::{Context, EventEmitter};
use hn_api::User;

use super::batch::{Batch, Batched, Changed};
use super::{AppState, prefs};

#[derive(Default)]
pub struct UserStore {
    users: HashMap<String, User>,
    avatars: HashMap<String, Option<PathBuf>>,
    /// When each user last posted: the time of their newest submission.
    active: HashMap<String, i64>,
    pending_users: HashSet<String>,
    /// Names Hacker News had no user for, last time it was asked.
    missing: HashSet<String>,
    batch: Batch<String>,
}

/// Names whose profile or avatar changed.
impl EventEmitter<Changed<String>> for UserStore {}

impl Batched<String> for UserStore {
    fn batch(&mut self) -> &mut Batch<String> {
        &mut self.batch
    }
}

impl UserStore {
    pub fn user(&self, name: &str) -> Option<&User> {
        self.users.get(name)
    }

    /// Whether Hacker News has no user called `name` (as of the last ask).
    pub fn missing(&self, name: &str) -> bool {
        self.missing.contains(name)
    }

    /// Ask Hacker News about `name` again, even if it had no such user.
    pub fn retry(&mut self, name: &str, cx: &mut Context<Self>) {
        self.missing.remove(name);
        self.ensure_user(name, cx);
        self.mark([name.to_string()], cx);
    }

    /// When `name` last posted, once their newest submission has loaded.
    pub fn last_active(&self, name: &str) -> Option<i64> {
        self.active.get(name).copied()
    }

    /// Local avatar file; `None` while loading or unavailable.
    pub fn avatar(&self, name: &str) -> Option<PathBuf> {
        self.avatars.get(name).cloned().flatten()
    }

    pub fn ensure_avatar(&mut self, name: &str, cx: &mut Context<Self>) {
        if self.avatars.contains_key(name) || !prefs::get(cx).avatars {
            return;
        }
        self.avatars.insert(name.to_string(), None);
        let (hub, name) = (AppState::hub(cx).clone(), name.to_string());
        let spec = prefs::get(cx).avatar.clone();
        cx.spawn(async move |this, cx| {
            let path = hub.avatar(name.clone(), spec.clone()).await;
            if path.is_some() {
                let _ = this.update(cx, |this, cx| {
                    // The look changed while this one downloaded.
                    if prefs::get(cx).avatar != spec {
                        return;
                    }
                    this.avatars.insert(name.clone(), path);
                    this.mark([name], cx);
                });
            }
        })
        .detach();
    }

    /// Forget every avatar so faces load again in the current look.
    pub fn reset_avatars(&mut self, cx: &mut Context<Self>) {
        let names: Vec<String> = self.avatars.drain().map(|(name, _)| name).collect();
        self.mark(names, cx);
    }

    pub fn ensure_user(&mut self, name: &str, cx: &mut Context<Self>) {
        if self.users.contains_key(name) || !self.pending_users.insert(name.to_string()) {
            return;
        }
        self.fetch(name.to_string(), cx);
    }

    /// Re-fetch users already shown (karma changes in real time).
    pub fn refresh(&mut self, names: &[String], cx: &mut Context<Self>) {
        let known: Vec<String> = names.iter().filter(|n| self.users.contains_key(*n)).cloned().collect();
        for name in known {
            self.fetch(name, cx);
        }
    }

    /// The time of `name`'s newest submission, for the activity badge.
    fn fetch_active(&mut self, name: String, newest: hn_api::ItemId, cx: &mut Context<Self>) {
        let hub = AppState::hub(cx).clone();
        cx.spawn(async move |this, cx| {
            let Some(item) = hub.items(vec![newest]).await.into_iter().next() else { return };
            let _ = this.update(cx, |this, cx| {
                if this.active.insert(name.clone(), item.time) != Some(item.time) {
                    this.mark([name], cx);
                }
            });
        })
        .detach();
    }

    fn fetch(&mut self, name: String, cx: &mut Context<Self>) {
        let hub = AppState::hub(cx).clone();
        cx.spawn(async move |this, cx| {
            let user = hub.user(name.clone()).await;
            let _ = this.update(cx, |this, cx| {
                this.pending_users.remove(&name);
                // Offline, nothing is known either way.
                if user.is_none() && !crate::ui::offline_note::offline(cx) && this.missing.insert(name.clone()) {
                    this.mark([name.clone()], cx);
                }
                if let Some(user) = user
                    && this.users.get(&name) != Some(&user)
                {
                    let newest = user.submitted.first().copied();
                    this.users.insert(name.clone(), user);
                    this.mark([name.clone()], cx);
                    if let Some(id) = newest {
                        this.fetch_active(name, id, cx);
                    }
                }
            });
        })
        .detach();
    }
}

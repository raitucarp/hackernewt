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
    pending_users: HashSet<String>,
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

    fn fetch(&mut self, name: String, cx: &mut Context<Self>) {
        let hub = AppState::hub(cx).clone();
        cx.spawn(async move |this, cx| {
            let user = hub.user(name.clone()).await;
            let _ = this.update(cx, |this, cx| {
                this.pending_users.remove(&name);
                if let Some(user) = user
                    && this.users.get(&name) != Some(&user)
                {
                    this.users.insert(name.clone(), user);
                    this.mark([name], cx);
                }
            });
        })
        .detach();
    }
}

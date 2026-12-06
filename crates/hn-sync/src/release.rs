//! The update check: the newest HackerNewt release on GitHub.

use std::future::Future;

use hn_api::release::{self, Release};

use crate::hub::Hub;

impl Hub {
    /// The newest published release, or `None` when GitHub cannot be
    /// reached (the failure is logged).
    pub fn latest_release(&self) -> impl Future<Output = Option<Release>> + use<> {
        let api = self.api.clone();
        let task = self.spawn(async move { release::latest(&api).await.inspect_err(|err| log::warn!("update check failed: {err}")).ok() });
        async move { task.await.flatten() }
    }
}

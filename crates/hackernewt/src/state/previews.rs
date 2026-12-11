//! Link previews for story URLs.

use std::collections::HashMap;

use gpui_kit::{Context, EventEmitter};
use hn_sync::PreviewCard;

use super::AppState;
use super::batch::{Batch, Batched, Changed};

#[derive(Default)]
pub struct PreviewStore {
    /// `None` = loading or no preview available.
    cards: HashMap<String, Option<PreviewCard>>,
    batch: Batch<String>,
}

/// URLs whose preview arrived.
impl EventEmitter<Changed<String>> for PreviewStore {}

impl Batched<String> for PreviewStore {
    fn batch(&mut self) -> &mut Batch<String> {
        &mut self.batch
    }
}

impl PreviewStore {
    pub fn card(&self, url: &str) -> Option<&PreviewCard> {
        self.cards.get(url).and_then(Option::as_ref)
    }

    pub fn ensure(&mut self, url: &str, cx: &mut Context<Self>) {
        if self.cards.contains_key(url) {
            return;
        }
        self.cards.insert(url.to_string(), None);
        let (hub, url) = (AppState::hub(cx).clone(), url.to_string());
        cx.spawn(async move |this, cx| {
            let card = hub.preview(url.clone()).await;
            if card.is_some() {
                let _ = this.update(cx, |this, cx| {
                    if let Some(words) = card.as_ref().and_then(|c| c.preview.words) {
                        super::site_time::note(&url, super::reading_time::minutes(words), cx);
                    }
                    this.cards.insert(url.clone(), card);
                    this.mark([url], cx);
                });
            }
        })
        .detach();
    }
}

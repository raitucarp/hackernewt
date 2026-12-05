//! End-to-end check against the live API: `cargo run -p hn-sync --example smoke`.

use std::time::Duration;

use hn_api::StoryList;
use hn_cache::AppPaths;
use hn_sync::{Hub, Snapshot};

fn main() {
    let root = std::env::temp_dir().join("hackernewt-smoke");
    let hub = Hub::start_at(AppPaths::under(&root)).expect("hub");
    futures::executor::block_on(async {
        let ids = hub.list(StoryList::Top).await;
        let items = hub.items(ids.iter().take(3).copied().collect()).await;
        for item in &items {
            println!("top: [{}] {} by {} ({} pts)", item.id, item.title(), item.author(), item.score);
        }
        println!("cached after fetch: {}", hub.cached_items(ids[..3].to_vec()).await.len());

        let avatar = hub.avatar(items[0].author().to_string(), Default::default()).await;
        println!("avatar file: {avatar:?}");
        if let Some(url) = items.iter().find_map(|i| i.url.clone()) {
            let card = hub.preview(url).await;
            println!("preview: {:?}", card.map(|c| (c.preview.title, c.image.is_some())));
        }

        let updates = hub.watch_updated_profiles();
        let deadline = std::time::Instant::now() + Duration::from_secs(15);
        while std::time::Instant::now() < deadline {
            match updates.recv_async().await {
                Ok(Snapshot::Status(s)) => println!("profiles stream: {s:?}"),
                Ok(Snapshot::Data(names)) => {
                    println!("profiles update: {} names, e.g. {:?}", names.len(), &names[..3.min(names.len())]);
                    break;
                }
                Err(_) => break,
            }
        }

        let jobs = hub.watch_jobs();
        while let Ok(snapshot) = jobs.recv_async().await {
            if let Snapshot::Data(entries) = snapshot {
                for e in entries.iter().take(6) {
                    let tags: Vec<_> = e.posting.tags().into_iter().map(|t| t.label).collect();
                    println!("job: {}\n     tags: {tags:?}\n     tagline: {:?}", e.posting.raw, e.posting.tagline);
                }
                break;
            }
        }
    });
}

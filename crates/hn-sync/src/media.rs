//! Downloads for avatars and link previews, persisted in the media cache.

use std::future::Future;
use std::path::PathBuf;
use std::time::Duration;

use hn_api::HnClient;
use hn_api::avatar::AvatarSpec;
use hn_api::avatar_options::{self, OptionDef};
use hn_api::opengraph::{self, LinkPreview};
use hn_cache::{MediaCache, MediaKind};
use tokio::sync::Semaphore;

use crate::hub::Hub;

/// At most this many image/page downloads at once.
static DOWNLOADS: Semaphore = Semaphore::const_new(8);
const AVATAR_PX: u32 = 128;
const IMAGE_LIMIT: usize = 4 * 1024 * 1024;
const PREVIEW_TTL: Duration = Duration::from_secs(7 * 24 * 3600);
/// Pages that refused us are asked again after this long.
const RETRY_TTL: Duration = Duration::from_secs(6 * 3600);

/// A link preview plus its locally cached image.
#[derive(Debug, Clone, PartialEq)]
pub struct PreviewCard {
    pub preview: LinkPreview,
    pub image: Option<PathBuf>,
    /// The site's icon, for the compact card shown when a page refuses us.
    pub icon: Option<PathBuf>,
}

impl Hub {
    /// Local PNG of the DiceBear avatar for `username`, drawn as `spec`
    /// says. Each look is cached on its own, so switching back is instant.
    pub fn avatar(&self, username: String, spec: AvatarSpec) -> impl Future<Output = Option<PathBuf>> + use<> {
        let (api, media) = (self.api.clone(), self.media.clone());
        let task = self.spawn(async move {
            let url = spec.url(&username, AVATAR_PX);
            download(&api, &media, MediaKind::Avatar, &url).await
        });
        async move { task.await.flatten() }
    }

    /// A style's own options (eyes, hair, colours…), from its DiceBear
    /// schema. The schema is cached with the avatars.
    pub fn avatar_options(&self, style: String) -> impl Future<Output = Option<Vec<OptionDef>>> + use<> {
        let (api, media) = (self.api.clone(), self.media.clone());
        let task = self.spawn(async move {
            let path = download(&api, &media, MediaKind::Avatar, &avatar_options::schema_url(&style)).await?;
            let json = tokio::fs::read_to_string(path).await.ok()?;
            Some(avatar_options::parse_schema(&json))
        });
        async move { task.await.flatten() }
    }

    /// Local copy of an avatar image at `url` (option previews).
    pub fn avatar_image(&self, url: String) -> impl Future<Output = Option<PathBuf>> + use<> {
        let (api, media) = (self.api.clone(), self.media.clone());
        let task = self.spawn(async move { download(&api, &media, MediaKind::Avatar, &url).await });
        async move { task.await.flatten() }
    }

    /// A picture a comment links to (an image, or a video's thumbnail),
    /// cached like the images of link previews.
    pub fn picture(&self, url: String) -> impl Future<Output = Option<PathBuf>> + use<> {
        let (api, media) = (self.api.clone(), self.media.clone());
        let task = self.spawn(async move { download(&api, &media, MediaKind::Preview, &url).await });
        async move { task.await.flatten() }
    }

    /// OpenGraph preview of `url`, cached for a week, with its image.
    pub fn preview(&self, url: String) -> impl Future<Output = Option<PreviewCard>> + use<> {
        let (api, media, store) = (self.api.clone(), self.media.clone(), self.store.clone());
        let task = self.spawn(async move {
            let cached = store.preview(&url).filter(|s| s.is_fresh(if s.value.is_empty() { RETRY_TTL } else { PREVIEW_TTL }));
            let preview = match cached {
                Some(hit) => hit.value,
                None => {
                    let fetched = {
                        let _permit = DOWNLOADS.acquire().await.ok()?;
                        opengraph::fetch(&api, &url).await
                    };
                    let preview = fetched.inspect_err(|err| log::debug!("preview {url}: {err}")).unwrap_or_else(|_| LinkPreview::fallback(&url));
                    let _ = store.put_preview(&preview);
                    preview
                }
            };
            let mut preview = preview;
            if preview.icon.is_none() {
                preview.icon = opengraph::default_icon(&url);
            }
            let image = match &preview.image {
                Some(src) => download(&api, &media, MediaKind::Preview, src).await,
                None => None,
            };
            let icon = match &preview.icon {
                Some(src) => download(&api, &media, MediaKind::Preview, src).await,
                None => None,
            };
            Some(PreviewCard { preview, image, icon })
        });
        async move { task.await.flatten() }
    }
}

impl Hub {
    /// The readable text of the page at `url` (reading mode), or why not.
    /// A saved story's article is read from the cache; any other is read
    /// again from the page each time it is opened.
    pub fn article(&self, url: String) -> impl Future<Output = Result<hn_api::article::Article, String>> + use<> {
        let (api, store) = (self.api.clone(), self.store.clone());
        let task = self.spawn(async move {
            if let Some(article) = store.kept_article(&url) {
                return Ok(article);
            }
            let _permit = DOWNLOADS.acquire().await.map_err(|err| err.to_string())?;
            hn_api::article::fetch(&api, &url).await.map_err(|err| err.to_string())
        });
        async move { task.await.unwrap_or_else(|| Err("the request was cancelled".into())) }
    }
}

/// Return the cached file for `url`, downloading it first if needed.
async fn download(api: &HnClient, media: &MediaCache, kind: MediaKind, url: &str) -> Option<PathBuf> {
    if let Some(path) = media.get(kind, url) {
        return Some(path);
    }
    let _permit = DOWNLOADS.acquire().await.ok()?;
    let bytes = api.bytes(url, IMAGE_LIMIT).await.inspect_err(|err| log::debug!("download {url}: {err}")).ok()?;
    if bytes.is_empty() {
        return None;
    }
    media.put(kind, url, &bytes).ok()
}

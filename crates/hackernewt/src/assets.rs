//! Asset source: HackerNewt's own icons and brand art, then GPUI Kit's.

use std::borrow::Cow;

use gpui_kit::{AssetSource, SharedString};

use crate::ui::icons::AppIcon;

pub const LOGO: &str = "brand/logo.svg";
const LOGO_BYTES: &[u8] = include_bytes!("../assets/brand/logo.svg");

pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        if path == LOGO {
            return Ok(Some(Cow::Borrowed(LOGO_BYTES)));
        }
        if let Some(bytes) = AppIcon::embedded(path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        let mut own: Vec<SharedString> = AppIcon::ALL.iter().map(|icon| SharedString::from(icon.path())).filter(|p| p.starts_with(path)).collect();
        own.extend(gpui_kit::assets::Assets.list(path)?);
        Ok(own)
    }
}

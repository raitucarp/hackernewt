//! The pictures comments link to (see `util::media_links`), downloaded once
//! into the media cache and drawn under the comment.

use std::collections::HashMap;
use std::path::PathBuf;

use gpui_kit::{App, Global};

use super::AppState;

#[derive(Clone, Debug, PartialEq)]
pub enum Picture {
    Loading,
    Ready(PathBuf),
    /// It couldn't be downloaded (or isn't an image).
    Failed,
}

#[derive(Default)]
struct Pictures(HashMap<String, Picture>);

impl Global for Pictures {}

/// The picture at `url`, starting its download the first time it's asked for.
pub fn get(url: &str, cx: &mut App) -> Picture {
    if let Some(known) = cx.default_global::<Pictures>().0.get(url) {
        return known.clone();
    }
    cx.default_global::<Pictures>().0.insert(url.to_string(), Picture::Loading);
    let (task, url) = (AppState::hub(cx).picture(url.to_string()), url.to_string());
    cx.spawn(async move |cx| {
        let got = task.await.map_or(Picture::Failed, Picture::Ready);
        cx.update(|cx| {
            cx.default_global::<Pictures>().0.insert(url, got);
            cx.refresh_windows();
        });
    })
    .detach();
    Picture::Loading
}

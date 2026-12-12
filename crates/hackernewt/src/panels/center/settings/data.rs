//! Data & sync: how fresh data arrives (live stream, polling, paused), how
//! much each feed shows, and the local cache.

use gpui_kit::prelude::*;
use gpui_kit::{Context, Render, SharedString, Window, div, px};
use hn_sync::CacheUsage;

use super::controls::{card, heading, row};
use super::data_rows;

#[path = "menu_recent.rs"]
mod menu_recent;
#[path = "retitled.rs"]
mod retitled;
use crate::state::prefs;
use crate::state::{AppState, account};
use crate::theme::Palette;
use crate::ui::icons::AppIcon;
use crate::ui::pill::pill;

pub struct DataPane {
    usage: Option<CacheUsage>,
    clearing: bool,
    notice: Option<SharedString>,
}

impl DataPane {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut this = Self { usage: None, clearing: false, notice: None };
        this.measure(cx);
        this
    }

    fn measure(&mut self, cx: &mut Context<Self>) {
        let task = AppState::hub(cx).cache_usage();
        cx.spawn(async move |this, cx| {
            let usage = task.await;
            let _ = this.update(cx, |this, cx| {
                this.usage = Some(usage);
                cx.notify();
            });
        })
        .detach();
    }

    fn clear(&mut self, cx: &mut Context<Self>) {
        if self.clearing {
            return;
        }
        self.clearing = true;
        let task = AppState::hub(cx).clear_cache();
        cx.spawn(async move |this, cx| {
            let ok = task.await;
            let _ = this.update(cx, |this, cx| {
                this.clearing = false;
                this.notice = Some(
                    if ok {
                        "Cache cleared. Everything on screen reloads as you browse."
                    } else {
                        "Some files could not be removed; see the log."
                    }
                    .into(),
                );
                AppState::users(cx).update(cx, |users, cx| users.reset_avatars(cx));
                this.measure(cx);
            });
        })
        .detach();
    }
}

fn mb(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_048_576.)
}

impl Render for DataPane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let prefs = prefs::get(cx).clone();
        let (sync, reading) = (data_rows::sync_card(&prefs, &p), data_rows::reading_card(&prefs, &p));
        let usage = match self.usage {
            Some(u) => format!("Stories and comments {} · images {}", mb(u.database), mb(u.media)),
            None => "Measuring…".into(),
        };
        let folder = AppState::hub(cx).paths().database().parent().map(|d| crate::demo::shown(d, cx)).unwrap_or_default();
        let signed_in = account::user(cx).is_some();
        let cache = card(
            [row(
                "Stored on this device",
                usage,
                pill("cache-clear", if self.clearing { "Clearing…" } else { "Clear cache" }, AppIcon::Refresh, false, &p).on_click(cx.listener(|this, _, _, cx| this.clear(cx))),
                &p,
            )
            .into_any_element()],
            &p,
        );
        let log_file = AppState::hub(cx).paths().logs().join("hackernewt.log");
        let logs = card(
            [row(
                "Logs",
                "This session and the one before. Attach them when you report a bug.",
                pill("logs-show", "Show log file", AppIcon::Folder, false, &p).on_click(move |_, _, cx| cx.reveal_path(&log_file)),
                &p,
            )
            .into_any_element()],
            &p,
        );
        let kept = if signed_in {
            "Settings, saved jobs, reading history, saved posts with their threads and articles, and your sign-in are kept."
        } else {
            "Settings, saved jobs, reading history, and saved posts with their threads and articles are kept."
        };
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(heading("Real-time", &p))
            .child(sync)
            .child(super::sync_folder::section(&p, cx))
            .child(super::sync_folder::ebooks(&p, cx))
            .child(heading("Reading", &p))
            .child(reading)
            .child(super::morning::section(&p, cx))
            .child(super::rising::section(&p, cx))
            .child(menu_recent::section(&p, cx))
            .child(retitled::section(&p, cx))
            .child(heading("Cache", &p))
            .child(cache)
            .child(div().pt(px(6.)).text_xs().text_color(p.subtle).child(format!("{kept} Folder: {folder}")))
            .child(heading("Troubleshooting", &p))
            .child(logs)
            .when_some(self.notice.clone(), |el, notice| el.child(div().text_xs().text_color(p.live).child(notice)))
    }
}

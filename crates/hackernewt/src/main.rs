//! HackerNewt — a real-time desktop client for Hacker News.
//!
//! Layout: custom title bar (logo, search, settings, theme toggle, window controls)
//! above three resizable panels — navigation + job board on the left, the
//! story feed / thread / profile in the center, live profiles + live
//! activity on the right.

// A GUI app on Windows: without this the exe is a console program, and
// opening it from the Start menu also opens a console window that closes
// the app with it. Debug builds keep the console so `cargo run` shows logs.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod assets;
mod keys;
mod logging;
mod panels;
mod state;
mod theme;
mod ui;
mod util;
mod window;
mod workspace;

use gpui_kit::application;

fn main() {
    logging::init(&hn_cache::AppPaths::resolve().logs());
    log::info!("HackerNewt {} starting on {} {}", env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::env::consts::ARCH);
    let hub = match hn_sync::Hub::start() {
        Ok(hub) => hub,
        Err(err) => {
            log::error!("HackerNewt cannot start its data engine: {err}");
            std::process::exit(1);
        }
    };
    application().with_assets(assets::AppAssets).run(move |cx| {
        // Before any window or notification: names the app in system notifications.
        cx.set_app_identity(window::APP_ID, "HackerNewt");
        gpui_kit::init(cx);
        state::init(hub, cx);
        theme::init(cx);
        keys::init(cx);
        util::browser::init(cx);
        window::open_main(cx);
    });
}

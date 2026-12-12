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
mod demo;
mod desktop;
mod keys;
mod keys_copy;
mod keys_custom;
mod keys_goto;
mod keys_later;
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
    let mut demo = demo::Demo::from_args().map(|demo| demo.unwrap_or_else(|err| quit(&err)));
    let started = demo.as_mut().map(|demo| demo.start().unwrap_or_else(|err| quit(&err)));
    let paths = started.as_ref().map_or_else(hn_cache::AppPaths::resolve, |(paths, _)| paths.clone());
    logging::init(&paths.logs());
    log::info!("HackerNewt {} starting on {} {}", env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::env::consts::ARCH);
    // Another copy on the same files: it comes forward instead (demo runs never share).
    let ask = desktop::instance::Ask::from_args(&std::env::args().collect::<Vec<_>>());
    let instance = desktop::instance::file(&paths.database());
    if demo.is_none() && desktop::instance::hand_off(&instance, ask) {
        log::info!("HackerNewt is already running: passed it {ask:?}");
        return;
    }
    let hub = match started {
        Some((paths, fixture)) => hn_sync::Hub::start_demo(paths, fixture),
        None => hn_sync::Hub::start(),
    };
    let hub = match hub {
        Ok(hub) => hub,
        Err(err) => {
            log::error!("HackerNewt cannot start its data engine: {err}");
            std::process::exit(1);
        }
    };
    // Demo --offline: before any state starts, so all of it sees offline from the first frame.
    if demo.as_ref().is_some_and(|demo| demo.offline) {
        hub.show_offline();
    }
    application().with_assets(assets::AppAssets).run(move |cx| {
        // Before any window or notification: names the app in system notifications.
        cx.set_app_identity(window::APP_ID, "HackerNewt");
        gpui_kit::init(cx);
        state::init(hub, cx);
        theme::init(cx);
        keys::init(cx);
        util::browser::init(cx);
        if let Some(demo) = demo.take() {
            demo::apply(demo, cx);
        }
        desktop::init(instance, cx);
        window::open_main(cx);
        // Started from a jump list task with no copy running: do it now.
        if let Some(route) = ask.route().filter(|_| crate::demo::get(cx).is_none()) {
            state::AppState::go(route, cx);
        }
    });
}

/// Stop before the app starts, saying why (bad demo flags or fixture).
fn quit(why: &str) -> ! {
    eprintln!("HackerNewt: {why}");
    std::process::exit(2);
}

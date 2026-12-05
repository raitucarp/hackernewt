//! HackerNewt — a real-time desktop client for Hacker News.
//!
//! Layout: custom title bar (logo, search, settings, theme toggle, window controls)
//! above three resizable panels — navigation + job board on the left, the
//! story feed / thread / profile in the center, live profiles + live
//! activity on the right.

mod assets;
mod keys;
mod panels;
mod state;
mod theme;
mod ui;
mod util;
mod window;
mod workspace;

use gpui_kit::application;

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("hackernewt=info,hn_sync=info")).init();
    log::info!("HackerNewt {} starting", env!("CARGO_PKG_VERSION"));
    let hub = match hn_sync::Hub::start() {
        Ok(hub) => hub,
        Err(err) => {
            eprintln!("HackerNewt cannot start its data engine: {err}");
            std::process::exit(1);
        }
    };
    application().with_assets(assets::AppAssets).run(move |cx| {
        gpui_kit::init(cx);
        state::init(hub, cx);
        theme::init(cx);
        keys::init(cx);
        util::browser::init(cx);
        window::open_main(cx);
    });
}

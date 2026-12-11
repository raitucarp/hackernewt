//! The tray icon on Linux: a StatusNotifierItem over D-Bus (KDE Plasma,
//! GNOME with the AppIndicator extension, Xfce, Cinnamon, …) through
//! ksni, which needs no GTK. As on Windows, its tooltip and menu say how
//! many replies are unread, how many new posts people you follow have
//! made and how today's reading goal stands; clicking it brings the window forward; the menu opens Inbox,
//! Following, or quits. A desktop with no tray host just has no icon.

use std::time::Duration;

use gpui_kit::{App, AppContext as _, BorrowAppContext as _, Global};
use ksni::blocking::{Handle, TrayMethods as _};
use ksni::menu::{MenuItem, StandardItem};

use super::Signal;
use crate::state::{Route, catch_up, follows, inbox, reading_goal};

/// The icon's side, in pixels, scaled down from the bundled 256.
const SIDE: usize = 64;

/// What the tray service shows; it runs on its own thread.
struct Newt {
    tx: flume::Sender<Signal>,
    replies: usize,
    posts: usize,
    /// Today's reading goal, when one is set.
    goal: Option<String>,
    /// Watched threads with new comments, for Catch up.
    catch: usize,
    icon: Vec<ksni::Icon>,
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

impl ksni::Tray for Newt {
    fn id(&self) -> String {
        "hackernewt".into()
    }

    fn title(&self) -> String {
        "HackerNewt".into()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        self.icon.clone()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        let description = match (self.replies, self.posts) {
            (0, 0) => "Nothing new".to_string(),
            (r, 0) => plural(r, "unread reply", "unread replies"),
            (0, f) => format!("{} from people you follow", plural(f, "new post", "new posts")),
            (r, f) => format!("{}, {} from people you follow", plural(r, "unread reply", "unread replies"), plural(f, "new post", "new posts")),
        };
        let description = self.goal.as_ref().map_or(description.clone(), |goal| {
            format!(
                "{description}
{goal}"
            )
        });
        ksni::ToolTip { title: "HackerNewt".into(), description, ..Default::default() }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.tx.send(Signal::Show);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let item = |label: String, signal: fn() -> Signal| -> MenuItem<Self> {
            StandardItem {
                label,
                activate: Box::new(move |tray: &mut Self| {
                    let _ = tray.tx.send(signal());
                }),
                ..Default::default()
            }
            .into()
        };
        let inbox = if self.replies == 0 {
            "Inbox: no unread replies".to_string()
        } else {
            format!("Inbox: {}", plural(self.replies, "unread reply", "unread replies"))
        };
        let following = if self.posts == 0 {
            "Following: nothing new".to_string()
        } else {
            format!("Following: {}", plural(self.posts, "new post", "new posts"))
        };
        vec![
            item("Open HackerNewt".into(), || Signal::Show),
            MenuItem::Separator,
            item(inbox, || Signal::Go(Route::Inbox)),
            item(following, || Signal::Go(Route::Following)),
            StandardItem { enabled: self.catch > 0, ..catch_up_item(catch_up::tray_label(self.catch)) }.into(),
            StandardItem { label: self.goal.clone().unwrap_or_else(|| "Daily goal: off (set one on History)".into()), enabled: false, ..Default::default() }.into(),
            MenuItem::Separator,
            item("Quit HackerNewt".into(), || Signal::Quit),
        ]
    }
}

/// The Catch up entry; `menu` decides whether it's greyed out.
fn catch_up_item(label: String) -> StandardItem<Newt> {
    StandardItem {
        label,
        activate: Box::new(|tray: &mut Newt| {
            let _ = tray.tx.send(Signal::CatchUp);
        }),
        ..Default::default()
    }
}

#[derive(Default)]
struct Tray {
    handle: Option<Handle<Newt>>,
    /// The tray is being started on another thread.
    starting: bool,
    shown: (usize, usize, Option<String>, usize),
}

impl Global for Tray {}

/// Whether a tray host is showing the icon.
pub(super) fn shown(cx: &App) -> bool {
    cx.try_global::<Tray>().is_some_and(|t| t.handle.as_ref().is_some_and(|h| !h.is_closed()))
}

pub(super) fn init(tx: flume::Sender<Signal>, cx: &mut App) {
    cx.set_global(Tray::default());
    sync(&tx, cx);
    let watch = tx.clone();
    cx.observe_global::<super::prefs::Desktop>(move |cx| sync(&watch, cx)).detach();
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(Duration::from_secs(5)).await;
            cx.update(|cx| sync(&tx, cx));
        }
    })
    .detach();
}

/// Show or hide the icon as the setting says, and bring its counts up to date.
fn sync(tx: &flume::Sender<Signal>, cx: &mut App) {
    let (wanted, counts) = (super::get(cx).tray, (inbox::unread(cx), follows::unseen_count(cx), reading_goal::tray_now(cx), catch_up::waiting(cx)));
    let tray = cx.global::<Tray>();
    if !wanted {
        if let Some(handle) = &tray.handle {
            let _ = handle.shutdown();
        }
        cx.update_global::<Tray, _>(|tray, _| tray.handle = None);
        return;
    }
    if tray.handle.is_none() && !tray.starting {
        cx.update_global::<Tray, _>(|tray, _| tray.starting = true);
        let newt = Newt { tx: tx.clone(), replies: counts.0, posts: counts.1, goal: counts.2.clone(), catch: counts.3, icon: icon().into_iter().collect() };
        // Reaching D-Bus can take a moment; not on the window's thread.
        let started = cx.background_spawn(async move { newt.spawn() });
        cx.spawn(async move |cx| {
            let started = started.await.map_err(|err| log::warn!("no tray icon: {err}")).ok();
            cx.update(|cx| cx.update_global::<Tray, _>(|tray, _| (tray.handle, tray.starting, tray.shown) = (started, false, counts)));
        })
        .detach();
        return;
    }
    let now = counts.clone();
    if tray.shown != counts && tray.handle.as_ref().and_then(|h| h.update(|newt| (newt.replies, newt.posts, newt.goal, newt.catch) = now.clone())).is_some() {
        cx.update_global::<Tray, _>(|tray, _| tray.shown = counts);
    }
}

/// The app icon as ARGB pixels, scaled down from the bundled PNG.
fn icon() -> Option<ksni::Icon> {
    const PNG: &[u8] = include_bytes!("../../assets/windows/hackernewt-256.png");
    let mut decoder = png::Decoder::new(std::io::Cursor::new(PNG));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().ok()?;
    let mut rgba = vec![0; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut rgba).ok()?;
    let (w, h) = (frame.width as usize, frame.height as usize);
    let step = (w / SIDE).max(1);
    let (out_w, out_h) = (w / step, h / step);
    let mut data = Vec::with_capacity(out_w * out_h * 4);
    for y in 0..out_h {
        for x in 0..out_w {
            // The average of each step × step block, as ARGB.
            let mut sum = [0usize; 4];
            for dy in 0..step {
                for dx in 0..step {
                    let at = ((y * step + dy) * w + x * step + dx) * 4;
                    (0..4).for_each(|c| sum[c] += rgba[at + c] as usize);
                }
            }
            let n = step * step;
            data.extend([sum[3] / n, sum[0] / n, sum[1] / n, sum[2] / n].map(|v| v as u8));
        }
    }
    Some(ksni::Icon { width: out_w as i32, height: out_h as i32, data })
}

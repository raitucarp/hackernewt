//! One HackerNewt per data folder. The first to start listens on a port on
//! this computer only (127.0.0.1) and writes it, with a random token, to a
//! file beside its data; a later launch on the same folder passes on what
//! it was started for (just "show", or a jump list task) and quits, so the
//! running app comes forward instead of a second copy fighting over the
//! same files. A file left by a copy that's gone is simply ignored.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::Signal;
use crate::state::Route;

/// A jump list or Dock menu entry: its name and the page it opens.
pub type DockEntry = (&'static str, fn() -> Route);

/// The jump list (Windows) and Dock menu (macOS) entries, in order: the
/// jump list starts HackerNewt with `--dock-action <index>`.
pub const DOCK: [DockEntry; 3] = [("Inbox", || Route::Inbox), ("Following", || Route::Following), ("Daily digest", || Route::Digest)];

/// What a launch was started for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    Show,
    Dock(usize),
}

impl Ask {
    pub fn from_args(args: &[String]) -> Self {
        let n = args.iter().position(|a| a == "--dock-action").and_then(|i| args.get(i + 1)).and_then(|n| n.parse::<usize>().ok());
        n.filter(|n| *n < DOCK.len()).map_or(Ask::Show, Ask::Dock)
    }

    fn line(self) -> String {
        match self {
            Ask::Show => "show".to_string(),
            Ask::Dock(n) => format!("dock {n}"),
        }
    }

    fn parse(line: &str) -> Option<Self> {
        match line.split_once(' ') {
            None if line == "show" => Some(Ask::Show),
            Some(("dock", n)) => n.parse::<usize>().ok().filter(|n| *n < DOCK.len()).map(Ask::Dock),
            _ => None,
        }
    }

    /// The page it opens, if any.
    pub fn route(self) -> Option<Route> {
        match self {
            Ask::Show => None,
            Ask::Dock(n) => DOCK.get(n).map(|(_, route)| route()),
        }
    }
}

/// The file beside the data that names the running copy's port.
pub fn file(database: &Path) -> PathBuf {
    database.with_file_name("instance")
}

/// Pass `ask` to a HackerNewt already running on these files; whether one took it.
pub fn hand_off(file: &Path, ask: Ask) -> bool {
    let Ok(text) = std::fs::read_to_string(file) else { return false };
    let mut parts = text.split_whitespace();
    let (Some(Ok(port)), Some(token)) = (parts.next().map(str::parse::<u16>), parts.next()) else { return false };
    let Ok(mut stream) = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], port)), Duration::from_millis(400)) else { return false };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    if writeln!(stream, "{token} {}", ask.line()).is_err() {
        return false;
    }
    let mut reply = String::new();
    BufReader::new(stream).read_line(&mut reply).is_ok() && reply.trim() == "ok"
}

fn token() -> String {
    let random = || RandomState::new().build_hasher().finish();
    format!("{:016x}{:016x}", random(), random() ^ u64::from(std::process::id()))
}

/// Listen for later launches; what they ask arrives as signals.
pub(super) fn listen(file: PathBuf, tx: flume::Sender<Signal>) {
    let listener = match TcpListener::bind(("127.0.0.1", 0)) {
        Ok(listener) => listener,
        Err(err) => return log::warn!("can't listen for other launches: {err}"),
    };
    let (Ok(addr), token) = (listener.local_addr(), token()) else { return };
    if let Err(err) = std::fs::write(&file, format!("{} {token}", addr.port())) {
        return log::warn!("can't write {}: {err}", file.display());
    }
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut line = String::new();
            let Ok(mut writer) = stream.try_clone() else { continue };
            if BufReader::new(stream).read_line(&mut line).is_err() {
                continue;
            }
            let Some(ask) = line.trim().split_once(' ').filter(|(t, _)| *t == token).and_then(|(_, rest)| Ask::parse(rest)) else { continue };
            log::info!("another launch asked for {ask:?}");
            let signal = ask.route().map_or(Signal::Show, Signal::Go);
            if tx.send(signal).is_err() {
                break;
            }
            let _ = writer.write_all(b"ok\n");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_read_from_arguments_and_lines() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(Ask::from_args(&args(&["hackernewt.exe", "--dock-action", "2"])), Ask::Dock(2));
        assert_eq!(Ask::from_args(&args(&["hackernewt.exe", "--dock-action", "9"])), Ask::Show);
        assert_eq!(Ask::from_args(&args(&["hackernewt.exe"])), Ask::Show);
        assert_eq!(Ask::parse(&Ask::Dock(1).line()), Some(Ask::Dock(1)));
        assert_eq!(Ask::parse("show"), Some(Ask::Show));
        assert_eq!(Ask::parse("rm -rf"), None);
        assert_eq!(Ask::Dock(0).route(), Some(Route::Inbox));
    }

    #[test]
    fn hands_off_to_a_listener_with_the_token() {
        let dir = std::env::temp_dir().join(format!("hn-instance-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("instance");
        assert!(!hand_off(&file, Ask::Show), "nothing runs yet");
        let (tx, rx) = flume::unbounded();
        listen(file.clone(), tx);
        assert!(hand_off(&file, Ask::Dock(2)));
        assert!(matches!(rx.recv_timeout(Duration::from_secs(2)), Ok(Signal::Go(Route::Digest))));
        let port = std::fs::read_to_string(&file).unwrap().split_whitespace().next().unwrap().to_string();
        std::fs::write(&file, format!("{port} wrong-token")).unwrap();
        assert!(!hand_off(&file, Ask::Show), "a wrong token is refused");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

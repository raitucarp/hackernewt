//! Logs go to a file as well as stderr, so a release build on Windows, which
//! has no console, still leaves something to read after a problem.
//!
//! The file is `hackernewt.log` in the data folder's `logs` directory
//! ([`hn_cache::AppPaths::logs`]). Each start moves the last session's log to
//! `hackernewt.previous.log`, and a log that grows past [`MAX_BYTES`] is
//! rotated the same way, so the folder never holds much more than twice that.
//! Panics are logged too, with the thread and location. A second instance,
//! which cannot open the database anyway, logs to stderr only.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use env_logger::{Env, Target, WriteStyle};

/// Our crates at `info`; everything else only when it warns.
const FILTER: &str = "warn,hackernewt=info,hn_api=info,hn_cache=info,hn_jobs=info,hn_sync=info";
const MAX_BYTES: u64 = 8 * 1024 * 1024;

/// Start logging to `dir` and stderr. If the file cannot be opened, logs go
/// to stderr alone and the app still starts.
pub fn init(dir: &Path) {
    let mut builder = env_logger::Builder::from_env(Env::default().default_filter_or(FILTER));
    match LogFile::open(dir, MAX_BYTES) {
        Ok(file) => {
            builder.target(Target::Pipe(Box::new(file))).write_style(WriteStyle::Never);
        }
        Err(err) => eprintln!("HackerNewt: logging to stderr only; cannot write to {}: {err}", dir.display()),
    }
    builder.init();
    log_panics();
}

/// Record panics in the log before the default hook prints them.
fn log_panics() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        log::error!(target: "panic", "thread '{}' {info}", thread.name().unwrap_or("unnamed"));
        default(info);
    }));
}

/// The log file, copied to stderr, rotated when it grows too large.
struct LogFile {
    current: PathBuf,
    previous: PathBuf,
    file: File,
    written: u64,
    max: u64,
    /// Held while the app runs, so a second instance leaves the log alone
    /// instead of moving it aside under the first.
    _lock: File,
}

impl LogFile {
    fn open(dir: &Path, max: u64) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        let lock = OpenOptions::new().create(true).write(true).truncate(false).open(dir.join("hackernewt.lock"))?;
        lock.try_lock().map_err(|err| match err {
            TryLockError::WouldBlock => io::Error::other("another HackerNewt is already writing its log"),
            TryLockError::Error(err) => err,
        })?;
        let current = dir.join("hackernewt.log");
        let previous = dir.join("hackernewt.previous.log");
        let file = start(&current, &previous)?;
        Ok(Self { current, previous, file, written: 0, max, _lock: lock })
    }
}

/// Move the current log aside, replacing the previous one, and start afresh.
fn start(current: &Path, previous: &Path) -> io::Result<File> {
    if current.exists() {
        let _ = fs::rename(current, previous);
    }
    File::create(current)
}

impl Write for LogFile {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        // Without a console (Windows release builds) this quietly does nothing.
        let _ = io::stderr().write_all(buf);
        if self.written > 0 && self.written + buf.len() as u64 > self.max {
            self.file = start(&self.current, &self.previous)?;
            self.written = 0;
        }
        self.file.write_all(buf)?;
        self.written += buf.len() as u64;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        let _ = io::stderr().flush();
        self.file.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(dir: &Path, name: &str) -> String {
        fs::read_to_string(dir.join(name)).unwrap_or_default()
    }

    #[test]
    fn each_start_keeps_the_last_session() {
        let dir = tempfile::tempdir().unwrap();
        LogFile::open(dir.path(), MAX_BYTES).unwrap().write_all(b"first run\n").unwrap();
        LogFile::open(dir.path(), MAX_BYTES).unwrap().write_all(b"second run\n").unwrap();
        assert_eq!(read(dir.path(), "hackernewt.log"), "second run\n");
        assert_eq!(read(dir.path(), "hackernewt.previous.log"), "first run\n");
    }

    #[test]
    fn a_second_instance_leaves_the_running_log_alone() {
        let dir = tempfile::tempdir().unwrap();
        let mut first = LogFile::open(dir.path(), MAX_BYTES).unwrap();
        first.write_all(b"running\n").unwrap();
        assert!(LogFile::open(dir.path(), MAX_BYTES).is_err(), "the log is taken");
        first.write_all(b"still here\n").unwrap();
        assert_eq!(read(dir.path(), "hackernewt.log"), "running\nstill here\n");
        assert!(!dir.path().join("hackernewt.previous.log").exists());
    }

    #[test]
    fn a_full_log_rotates_instead_of_growing() {
        let dir = tempfile::tempdir().unwrap();
        let mut log = LogFile::open(dir.path(), 16).unwrap();
        log.write_all(b"0123456789\n").unwrap();
        log.write_all(b"abcdefghij\n").unwrap();
        assert_eq!(read(dir.path(), "hackernewt.log"), "abcdefghij\n");
        assert_eq!(read(dir.path(), "hackernewt.previous.log"), "0123456789\n");
    }

    #[test]
    fn an_oversized_line_is_still_written() {
        let dir = tempfile::tempdir().unwrap();
        let mut log = LogFile::open(dir.path(), 4).unwrap();
        log.write_all(b"longer than the limit\n").unwrap();
        assert_eq!(read(dir.path(), "hackernewt.log"), "longer than the limit\n");
    }
}
